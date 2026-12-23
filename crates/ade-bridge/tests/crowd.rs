#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ade_bridge::Bridge;
use ade_core::{
    BusEvent, BusRecv, EventBus, SessionId, Store, TaskSession, TraceEvent, TracePayload,
    spawn_recorder,
};
use serde_json::{Value, json};

use support::{bash, by, hook, stop, subagent};

const A_MOMENT: Duration = Duration::from_secs(1);
const SESSIONS: usize = 15;
const ROUNDS: usize = 100;

#[derive(Clone)]
struct Line {
    port: u16,
    token: String,
    session: SessionId,
}

impl Line {
    fn to(bridge: &Bridge, session: SessionId) -> Self {
        Self {
            port: bridge.port(),
            token: bridge.token().to_owned(),
            session,
        }
    }

    async fn send(&self, route: &str, event: &str, extra: Value) -> (u16, String) {
        let session = self.session.to_string();
        let path = format!("/{route}/{event}");
        let body = hook(event, extra);
        support::post(self.port, &path, Some(&self.token), Some(&session), &body).await
    }

    async fn tell(&self, event: &str, extra: Value) {
        assert_eq!(self.send("notify", event, extra).await.0, 204, "{event}");
    }

    async fn guarded(&self, call: Value) -> (Duration, (u16, String)) {
        let began = Instant::now();
        let answer = self.send("ask", "PreToolUse", call).await;
        (began.elapsed(), answer)
    }
}

async fn a_subagent_works(line: Line, name: String, at_work: Arc<AtomicBool>) {
    let agent = format!("a{name}");
    line.tell("SubagentStart", by(&agent, json!({}))).await;
    for round in 0..ROUNDS / 2 {
        ran(
            &line,
            |call| by(&agent, call),
            &format!("{name}-sub-{round}"),
        )
        .await;
    }
    line.tell("SubagentStop", by(&agent, json!({}))).await;
    at_work.store(false, Ordering::SeqCst);
}

async fn ran(line: &Line, by: impl Fn(Value) -> Value, mark: &str) {
    let mut call = bash(&format!("toolu_{mark}"), &format!("echo {mark}"));
    line.tell("PreToolUse", by(call.clone())).await;
    call["tool_response"] = json!({ "stdout": mark, "stderr": "" });
    line.tell("PostToolUse", by(call)).await;
}

async fn an_agent_works(line: Line, name: String, helped: Arc<AtomicBool>) -> Duration {
    let mut slowest = Duration::ZERO;
    for round in 0..ROUNDS {
        let mark = format!("{name}-main-{round}");
        if round % 20 == 0 {
            line.tell(
                "UserPromptSubmit",
                json!({ "prompt": format!("{mark} prompt") }),
            )
            .await;
        }
        let forbidden = round % 10 == 9;
        let command = match forbidden {
            true => format!("open -a Simulator --args {mark}"),
            false => format!("echo {mark}"),
        };
        let (took, (status, said)) = line.guarded(bash(&format!("toolu_{mark}"), &command)).await;
        slowest = slowest.max(took);
        assert_eq!(status, if forbidden { 200 } else { 204 }, "{mark}");
        assert_eq!(said.contains("\"deny\""), forbidden, "{mark}: {said}");
        if !forbidden {
            ran(&line, |call| call, &mark).await;
        }
        let message = json!({
            "message_id": mark, "index": 0, "final": true, "delta": format!("{mark} words"),
        });
        line.tell("MessageDisplay", message).await;
        if round % 20 == 19 {
            let helper = helped
                .load(Ordering::SeqCst)
                .then(|| subagent(&format!("a{name}")));
            let tasks: Vec<Value> = helper.into_iter().collect();
            let (status, _) = line
                .send("ask", "Stop", stop(&format!("{mark} words"), &tasks))
                .await;
            assert_eq!(status, 204);
        }
    }
    slowest
}

fn expected(name: &str, with_a_subagent: bool) -> Vec<String> {
    let mut wanted = Vec::new();
    for round in 0..ROUNDS {
        let mark = format!("{name}-main-{round}");
        if round % 20 == 0 {
            wanted.push(format!("{mark} prompt"));
        }
        wanted.push(match round % 10 {
            9 => format!("open -a Simulator --args {mark} = Not allowed"),
            _ => format!("echo {mark} = {mark}"),
        });
        wanted.push(format!("{mark} words"));
    }
    if with_a_subagent {
        let marks = (0..ROUNDS / 2).map(|round| format!("{name}-sub-{round}"));
        wanted.extend(marks.map(|mark| format!("echo {mark} = {mark}")));
    }
    wanted.sort();
    wanted
}

fn assert_same(found: &[String], wanted: &[String], name: &str) {
    let missing = wanted.iter().find(|row| !found.contains(row));
    let strange = found.iter().find(|row| !wanted.contains(row));
    assert_eq!((missing, strange), (None, None), "{name}");
    assert_eq!(found.len(), wanted.len(), "{name}");
}

fn shown(rows: &[TraceEvent]) -> Vec<String> {
    let mut shown: Vec<String> = rows
        .iter()
        .map(|row| match &row.payload {
            TracePayload::Command {
                command, output, ..
            } => format!("{command} = {output}"),
            TracePayload::Text { text } => text.clone(),
            other => format!("{other:?}"),
        })
        .collect();
    shown.sort();
    shown
}

#[tokio::test(flavor = "multi_thread")]
async fn fifteen_sessions_at_once_lose_nothing_mix_nothing_and_wait_for_nobody() {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(8_192);
    let mut heard = bus.subscribe();
    let store = Arc::new(Store::open(&home.path().join("usta.db")).unwrap());
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());
    let bridge = Bridge::start_with(home.path(), bus.clone(), "/bin/sh")
        .await
        .unwrap();
    let listening = tokio::spawn(async move {
        let mut rows: HashMap<SessionId, Vec<TraceEvent>> = HashMap::new();
        while let Ok(received) = tokio::time::timeout(A_MOMENT * 2, heard.recv()).await {
            let event = match received {
                BusRecv::Event(event) => event,
                other => panic!("{other:?}"),
            };
            if let BusEvent::Trace(row) = event {
                let rows = rows.entry(row.session_id).or_default();
                rows.retain(|known| known.id != row.id);
                rows.push(TraceEvent::clone(&row));
            }
        }
        rows
    });

    let mut agents = Vec::new();
    let mut subagents = Vec::new();
    for number in 0..SESSIONS {
        let session = TaskSession::new("Many", "", "/Users/dev/work/many");
        let line = Line::to(&bridge, session.id);
        bus.publish_session(session);
        let name = format!("s{number}");
        let helped = Arc::new(AtomicBool::new(number % 3 == 0));
        if number % 3 == 0 {
            let works = a_subagent_works(line.clone(), name.clone(), Arc::clone(&helped));
            subagents.push(tokio::spawn(works));
        }
        let working = tokio::spawn(an_agent_works(line.clone(), name.clone(), helped));
        agents.push((line.session, name, number % 3 == 0, working));
    }
    for subagent in subagents {
        subagent.await.unwrap();
    }
    let mut finished = Vec::new();
    for (session, name, with_a_subagent, working) in agents {
        let slowest = working.await.unwrap();
        assert!(slowest < A_MOMENT, "{name} waited {slowest:?}");
        finished.push((session, name, with_a_subagent));
    }
    let rows = listening.await.unwrap();
    assert!(recorder.flush().await);
    assert_eq!(rows.len(), SESSIONS);
    for (session, name, with_a_subagent) in finished {
        let wanted = expected(&name, with_a_subagent);
        assert_same(&shown(&rows[&session]), &wanted, &name);
        let stored = store.trace_events(session).unwrap();
        assert_same(&shown(&stored), &wanted, &name);
        assert!(rows[&session].iter().all(|row| !row.is_running()), "{name}");
    }
}
