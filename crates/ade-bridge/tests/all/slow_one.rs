use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use ade_bridge::Bridge;
use ade_core::{BusEvent, EventBus, SessionId, TaskSession, TraceKind};
use serde_json::json;
use tempfile::TempDir;

use crate::support::line::Line;
use crate::support::{PATIENCE, bash};

const SESSIONS: usize = 20;
const STUCK_FOR: Duration = Duration::from_secs(5);
const NOISE: Duration = Duration::from_millis(20);
const WORDS: usize = 30;

struct SlowDisk {
    transcript: PathBuf,
    spare: PathBuf,
}

impl SlowDisk {
    fn at(folder: &Path) -> Self {
        let transcript = folder.join("transcript.jsonl");
        let made = Command::new("/usr/bin/mkfifo").arg(&transcript).status();
        assert!(made.unwrap().success());
        let spare = folder.join("spare");
        fs::hard_link(&transcript, &spare).unwrap();
        Self { transcript, spare }
    }

    fn answers_again(&self) {
        let usual = self.spare.with_extension("usual");
        fs::write(&usual, "").unwrap();
        fs::rename(&usual, &self.transcript).unwrap();
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.spare)
            .unwrap();
    }
}

impl Drop for SlowDisk {
    fn drop(&mut self) {
        self.answers_again();
    }
}

struct House {
    _home: TempDir,
    _bridge: Bridge,
    bus: EventBus,
    lines: Vec<Line>,
}

async fn house() -> House {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(4_096);
    let bridge = Bridge::start_with(home.path(), bus.clone(), "/bin/sh")
        .await
        .unwrap();
    let mut lines = Vec::new();
    for _ in 0..SESSIONS {
        let session = TaskSession::new("One of many", "", "/Users/dev/work/many");
        lines.push(Line::to(&bridge, session.id));
        bus.publish_session(session);
    }
    House {
        _home: home,
        _bridge: bridge,
        bus,
        lines,
    }
}

async fn answers(line: Line, until: Instant) -> Vec<Duration> {
    let mut took = Vec::new();
    let mut number = 0;
    while Instant::now() < until {
        number += 1;
        let call = bash(&format!("toolu_{number}"), "ls");
        line.tell("PreToolUse", call.clone()).await;
        let (guard, answer) = line.guarded(call.clone()).await;
        assert_eq!(answer.0, 204);
        let began = Instant::now();
        let status = json!({ "model": { "display_name": "Haiku 5.5" } });
        assert_eq!(line.send("status", "", status).await.0, 200);
        took.extend([guard, began.elapsed()]);
        line.tell("PostToolUse", call).await;
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    took
}

fn percentile_95(mut took: Vec<Duration>) -> Duration {
    took.sort_unstable();
    took[took.len() * 95 / 100]
}

async fn p95_of(lines: &[Line], until: Instant) -> Duration {
    let working: Vec<_> = lines
        .iter()
        .map(|line| tokio::spawn(answers(line.clone(), until)))
        .collect();
    let mut took = Vec::new();
    for line in working {
        took.extend(line.await.unwrap());
    }
    assert!(!took.is_empty());
    percentile_95(took)
}

async fn a_stuck_session_works(line: &Line, disk: &SlowDisk) {
    let starts = json!({ "source": "startup", "transcript_path": disk.transcript });
    line.tell("SessionStart", starts).await;
    line.tell("PreToolUse", bash("toolu_stuck", "ls")).await;
    for number in 0..WORDS {
        let words = json!({
            "message_id": format!("m{number}"), "index": 0, "final": true,
            "delta": format!("word {number}"),
        });
        line.tell("MessageDisplay", words).await;
    }
}

async fn words_said_once_the_disk_answers(
    bus: &EventBus,
    session: SessionId,
    disk: &SlowDisk,
) -> Vec<String> {
    let mut heard = bus.queue(move |event| match event {
        BusEvent::Trace(row) => row.session_id == session && row.kind == TraceKind::Message,
        _ => false,
    });
    disk.answers_again();
    let mut words = Vec::new();
    while words.len() < WORDS {
        let next = tokio::time::timeout(PATIENCE, heard.recv()).await;
        if let Some(BusEvent::Trace(row)) = next.unwrap() {
            words.push(row.summary.clone());
        }
    }
    words
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nineteen_sessions_do_not_wait_for_the_disk_of_the_twentieth() {
    let folder = tempfile::tempdir().unwrap();
    let disk = SlowDisk::at(folder.path());
    let (usual, slow) = (house().await, house().await);
    a_stuck_session_works(&slow.lines[0], &disk).await;

    let until = Instant::now() + STUCK_FOR;
    let (without, with, (stuck, denied), alive) = tokio::join!(
        p95_of(&usual.lines[1..], until),
        p95_of(&slow.lines[1..], until),
        slow.lines[0].guarded(bash("toolu_ban", "open -a Simulator")),
        async {
            (
                slow.lines[0].is_alive().await,
                slow.lines[1].is_alive().await,
            )
        },
    );
    let session = slow.lines[0].session;
    let words = words_said_once_the_disk_answers(&slow.bus, session, &disk).await;
    println!("p95 of an answer: {without:?} without, {with:?} beside a stuck session");
    assert!(
        with <= without + NOISE,
        "{with:?} instead of {without:?}: somebody waited"
    );
    assert_eq!(alive, (false, true), "only the stuck one is told so");
    assert!(denied.1.contains("\"deny\""), "the ban holds: {denied:?}");
    assert!(stuck < Duration::from_secs(1), "{stuck:?}");

    let in_order: Vec<String> = (0..WORDS).map(|number| format!("word {number}")).collect();
    assert_eq!(words, in_order, "nothing is lost and nothing overtakes");
}
