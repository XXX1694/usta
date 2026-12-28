#![cfg(unix)]

use std::path::Path;
use std::sync::Arc;

use ade_bridge::Bridge;
use ade_core::team::Member;
use ade_core::{
    EventBus, Party, Recorder, SessionId, Standing, Store, Team, Teams, TraceEvent, TraceKind,
    WordKind, spawn_recorder,
};
use serde_json::{Value, json};

use crate::support::team::{A, launch, launched, stopped};
use crate::support::{Rig, bash, by};

struct Life {
    rig: Rig,
    store: Arc<Store>,
    recorder: Recorder,
}

async fn begins(file: &Path, known: Option<SessionId>, recalls: bool) -> Life {
    let store = Arc::new(Store::open(file).unwrap());
    let bus = EventBus::new(4096);
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());
    let home = tempfile::tempdir().unwrap();
    let bridge = Bridge::start_with(home.path(), bus.clone(), "/bin/sh")
        .await
        .unwrap();
    if recalls {
        bridge.recalls().reads(Arc::clone(&store));
    }
    let rig = match known {
        None => crate::support::rig_on(home, bus, bridge),
        Some(id) => {
            let session = store.session(id).unwrap().unwrap();
            let heard = bus.subscribe();
            bus.publish_session(session.clone());
            Rig {
                bridge,
                bus,
                session,
                heard,
                seen: Vec::new(),
                home,
            }
        }
    };
    Life {
        rig,
        store,
        recorder,
    }
}

impl Life {
    async fn ends(self) -> SessionId {
        assert!(self.recorder.flush().await);
        self.rig.session.id
    }

    async fn rows(&self) -> Vec<TraceEvent> {
        assert!(self.recorder.flush().await);
        self.store.trace_events(self.rig.session.id).unwrap()
    }
}

fn task(what: &str, name: Option<&str>, apart: bool) -> Value {
    let mut task = json!({ "description": what, "run_in_background": apart });
    if let Some(name) = name {
        task["name"] = name.into();
    }
    task
}

async fn works_and_reports(rig: &mut Rig, call: &str) {
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told("PreToolUse", by(A, bash(call, "make"))).await;
    let mut made = bash(call, "make");
    made["tool_response"] = json!({ "stdout": "ok", "stderr": "" });
    rig.told("PostToolUse", by(A, made)).await;
    rig.told("SubagentStop", by(A, stopped("Ported."))).await;
}

async fn one_that_went_apart(rig: &mut Rig, name: Option<&str>) {
    rig.told("UserPromptSubmit", json!({ "prompt": "Port it" }))
        .await;
    let task = task("Port one", name, true);
    rig.told("PreToolUse", launch("toolu_a", task.clone()))
        .await;
    rig.told("PostToolUse", launched("toolu_a", task, A)).await;
    works_and_reports(rig, "toolu_x").await;
    rig.stops("It is ported.", &[]).await;
}

async fn one_the_turn_waited_for(rig: &mut Rig) {
    rig.told("UserPromptSubmit", json!({ "prompt": "Port it" }))
        .await;
    let task = task("Port one", None, false);
    rig.told("PreToolUse", launch("toolu_a", task.clone()))
        .await;
    works_and_reports(rig, "toolu_x").await;
    let mut back = launch("toolu_a", task);
    back["tool_response"] = json!({
        "status": "completed", "agentId": A, "totalTokens": 31_000,
        "totalToolUseCount": 1, "totalDurationMs": 4_000,
        "content": [{ "type": "text", "text": "Ported." }],
    });
    rig.told("PostToolUse", back).await;
    rig.stops("It is ported.", &[]).await;
}

async fn is_woken(rig: &mut Rig, to: &str) {
    rig.told("UserPromptSubmit", json!({ "prompt": "Now build it" }))
        .await;
    let letter = json!({
        "tool_name": "SendMessage", "tool_use_id": "toolu_m",
        "tool_input": { "to": to, "summary": "Build it", "message": "And build it" },
    });
    rig.told("PreToolUse", letter.clone()).await;
    let mut woke = letter;
    woke["tool_response"] = json!({ "success": true, "resumedAgentId": A });
    rig.told("PostToolUse", woke).await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told("PreToolUse", by(A, bash("toolu_y", "make build")))
        .await;
}

fn the_only_team(rows: &[TraceEvent]) -> Team {
    let teams = Teams::from_events(rows);
    assert_eq!(teams.all().len(), 1, "it stands in the team it left");
    teams.latest().unwrap().clone()
}

fn launch_row(rows: &[TraceEvent]) -> &TraceEvent {
    let mut launches = rows.iter().filter(|row| row.kind == TraceKind::Subagent);
    launches.find(|row| row.parent_id.is_none()).unwrap()
}

fn stands_with_its_task(rows: &[TraceEvent]) {
    let picture = the_only_team(rows).picture(ade_core::time::now());
    let members: Vec<&Member> = picture.members.iter().collect();
    let [woken] = members.as_slice() else {
        panic!("{} stand there, one was launched", members.len());
    };
    assert_eq!(woken.key(), Some(launch_row(rows).id));
    assert_eq!(woken.task(), "Port one");
    assert_eq!((woken.standing(), woken.rounds()), (Standing::Works, 2));
    assert_eq!(woken.steps(), 2, "the step after the restart is its own");
    assert!(!picture.is_unplaced(launch_row(rows).id));
    let letters = picture.words.iter();
    let mut letters = letters.filter(|word| word.kind == WordKind::Message);
    let written = letters.next().unwrap();
    assert_eq!(written.to, Party::Member(launch_row(rows).id));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_woken_after_a_restart_stands_in_its_team_with_its_task() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let mut first = begins(&file, None, true).await;
    one_that_went_apart(&mut first.rig, None).await;
    let session = first.ends().await;

    let mut second = begins(&file, Some(session), true).await;
    is_woken(&mut second.rig, A).await;

    stands_with_its_task(&second.rows().await);
}

#[tokio::test(flavor = "multi_thread")]
async fn one_the_turn_waited_for_is_known_again_by_its_report() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let mut first = begins(&file, None, true).await;
    one_the_turn_waited_for(&mut first.rig).await;
    let session = first.ends().await;

    let mut second = begins(&file, Some(session), true).await;
    is_woken(&mut second.rig, A).await;

    stands_with_its_task(&second.rows().await);
}

#[tokio::test(flavor = "multi_thread")]
async fn after_a_restart_an_agent_is_still_found_by_its_name() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let mut first = begins(&file, None, true).await;
    one_that_went_apart(&mut first.rig, Some("porter")).await;
    let session = first.ends().await;

    let mut second = begins(&file, Some(session), true).await;
    is_woken(&mut second.rig, "porter").await;

    let rows = second.rows().await;
    stands_with_its_task(&rows);
    let picture = the_only_team(&rows).picture(ade_core::time::now());
    assert_eq!(picture.members[0].name(), Some("porter"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_history_that_opens_late_is_asked_with_the_next_hook() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let mut first = begins(&file, None, true).await;
    one_that_went_apart(&mut first.rig, None).await;
    let session = first.ends().await;

    let mut second = begins(&file, Some(session), false).await;
    second
        .rig
        .told("SessionStart", json!({ "source": "resume" }))
        .await;
    second.rig.bridge.recalls().reads(Arc::clone(&second.store));
    is_woken(&mut second.rig, A).await;

    stands_with_its_task(&second.rows().await);
}

fn steps_after_the_restart(rows: &[TraceEvent]) -> Vec<&TraceEvent> {
    let built =
        |row: &&TraceEvent| row.summary.contains("make build") || row.summary.contains("make test");
    rows.iter().filter(built).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_history_that_opens_after_the_agent_woke_neither_splits_it_nor_leaves_it_at_work() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let mut first = begins(&file, None, true).await;
    one_that_went_apart(&mut first.rig, None).await;
    let session = first.ends().await;

    let mut second = begins(&file, Some(session), false).await;
    is_woken(&mut second.rig, A).await;
    second.rig.bridge.recalls().reads(Arc::clone(&second.store));
    let rig = &mut second.rig;
    rig.told("PreToolUse", by(A, bash("toolu_z", "make test")))
        .await;
    rig.told("SubagentStop", by(A, stopped("Built."))).await;
    rig.stops("It is built.", &[]).await;

    let rows = second.rows().await;
    let steps = steps_after_the_restart(&rows);
    let [before, after] = steps.as_slice() else {
        panic!("{} steps after the restart, two were made", steps.len());
    };
    assert_eq!(
        before.parent_id, after.parent_id,
        "it works on in two places"
    );
    let teams = Teams::from_events(&rows);
    for team in teams.all() {
        let picture = team.picture(ade_core::time::now());
        for member in &picture.members {
            let (task, standing) = (member.task(), member.standing());
            assert!(!standing.is_open(), "{task:?} still stands {standing:?}");
        }
    }
}
