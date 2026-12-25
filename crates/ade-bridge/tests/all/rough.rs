use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_bridge::{Entry, Tail};
use ade_core::{
    BusEvent, BusRecv, Stage, Store, TaskSession, TraceEvent, TraceKind, spawn_recorder,
};
use serde_json::json;

use crate::support::{self, Rig, bash, hook, rig};

const MEBIBYTE: usize = 1024 * 1024;
const A_MOMENT: Duration = Duration::from_secs(1);

thread_local! {
    static HELD: Cell<isize> = const { Cell::new(0) };
    static MOST: Cell<isize> = const { Cell::new(0) };
}

struct Counting;

fn count(change: isize) {
    let _ = HELD.try_with(|held| {
        held.set(held.get() + change);
        let _ = MOST.try_with(|most| most.set(most.get().max(held.get())));
    });
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size().cast_signed());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        count(-layout.size().cast_signed());
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static MEMORY: Counting = Counting;

fn most_held(work: impl FnOnce()) -> usize {
    let before = HELD.get();
    MOST.set(before);
    work();
    (MOST.get() - before).unsigned_abs()
}

fn append(path: &Path, bytes: &[u8]) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(bytes).unwrap();
}

fn said(text: &str) -> String {
    let content = json!([{ "type": "text", "text": text }]);
    let line = json!({ "type": "assistant", "message": { "content": content } });
    format!("{line}\n")
}

fn texts(entries: &[Entry]) -> Vec<&str> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_line_cut_in_the_middle_of_a_letter_is_read_once_it_is_whole() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.jsonl");
    let mut tail = Tail::from_start(&path);
    let line = said("Готово, é");
    let half = line.find('о').unwrap() + 1;
    append(&path, &line.as_bytes()[..half]);
    assert_eq!(tail.read().unwrap(), []);
    append(&path, &line.as_bytes()[half..]);
    assert_eq!(texts(&tail.read().unwrap()), ["Готово, é"]);
}

#[test]
fn lines_that_make_no_sense_do_not_take_their_neighbours_with_them() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.jsonl");
    let mut broken = said("broken").into_bytes();
    let at = broken.windows(6).position(|it| it == b"broken").unwrap();
    broken[at] = 0xff;
    append(&path, said("one").as_bytes());
    append(&path, b"\"assistant\" is no JSON {{{\n\n\0\0\0\n");
    append(&path, &broken);
    append(&path, b"{\"type\":\"assistant\",\"message\":7}\n");
    append(&path, b"{\"type\":\"ai-title\",\"aiTitle\":{}}\n");
    append(&path, said("two").as_bytes());
    let entries = Tail::from_start(&path).read().unwrap();
    assert_eq!(texts(&entries), ["one", "two"]);
}

#[test]
fn words_are_not_lost_because_the_usage_beside_them_looks_new() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.jsonl");
    let usages = [
        json!({ "input_tokens": null }),
        json!([1]),
        json!({ "input_tokens": u64::MAX, "cache_read_input_tokens": u64::MAX }),
    ];
    for usage in &usages {
        let content = json!([{ "type": "text", "text": "kept" }]);
        let message = json!({ "content": content, "usage": usage });
        let line = json!({ "type": "assistant", "isSidechain": null, "message": message });
        append(&path, format!("{line}\n").as_bytes());
    }
    let entries = Tail::from_start(&path).read().unwrap();
    assert_eq!(texts(&entries), ["kept"; 3]);
}

fn a_hundred_megabytes(path: &Path) {
    let mut file = BufWriter::with_capacity(MEBIBYTE, File::create(path).unwrap());
    let picture = "A".repeat(MEBIBYTE);
    let small = json!({ "type": "user", "message": { "content": "x".repeat(900) } });
    let small = format!("{small}\n");
    for words in ["At work", "Still at work"] {
        for _ in 0..20 * MEBIBYTE / small.len() {
            file.write_all(small.as_bytes()).unwrap();
        }
        file.write_all(said(words).as_bytes()).unwrap();
    }
    file.write_all(b"{\"type\":\"user\",\"message\":{\"content\":\"")
        .unwrap();
    for _ in 0..60 {
        file.write_all(picture.as_bytes()).unwrap();
    }
    file.write_all(b"\"}}\n").unwrap();
    file.write_all(said("After the picture").as_bytes())
        .unwrap();
    file.flush().unwrap();
}

async fn guarded(rig: &Rig, session: &TaskSession) -> Duration {
    let began = Instant::now();
    let (status, _) = support::post(
        rig.bridge.port().unwrap(),
        "/ask/PreToolUse",
        Some(&rig.bridge.token()),
        Some(&session.id.to_string()),
        &hook("PreToolUse", bash("toolu_guard", "ls")),
    )
    .await;
    assert_eq!(status, 204);
    began.elapsed()
}

struct Read {
    answered_meanwhile: usize,
    slowest: Duration,
}

async fn a_hundred_megabytes_are_read() -> Read {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.jsonl");
    a_hundred_megabytes(&path);

    let mut tail = Tail::from_start(&path);
    let mut heard = Vec::new();
    let most = most_held(|| {
        for _ in 0..100 {
            heard.extend(tail.read().unwrap());
        }
    });
    let words = ["At work", "Still at work", "After the picture"];
    assert_eq!(texts(&heard), words);
    assert!(most < 24 * MEBIBYTE, "{} MiB at once", most / MEBIBYTE);

    let mut rig = rig().await;
    let other = TaskSession::new("Another", "", "/Users/dev/work/other");
    rig.bus.publish_session(other.clone());
    let start = json!({ "source": "startup", "transcript_path": path });
    rig.told("SessionStart", start).await;
    let mut answered_meanwhile = 0;
    let mut slowest = Duration::ZERO;
    for number in 0..100 {
        let call = hook("PreToolUse", bash(&format!("toolu_{number}"), "ls"));
        assert_eq!(rig.send("/notify/PreToolUse", &call).await.0, 204);
        slowest = slowest.max(guarded(&rig, &other).await);
        while let Some(received) = rig.heard.try_recv() {
            if let BusRecv::Event(event) = received {
                rig.seen.push(event);
            }
        }
        if rig.rows().iter().any(|row| row.summary == words[2]) {
            break;
        }
        answered_meanwhile += 1;
    }
    if rig.rows().iter().all(|row| row.summary != words[2]) {
        let is_last = |event: &BusEvent| match event {
            BusEvent::Trace(row) => (row.summary == words[2]).then_some(()),
            _ => None,
        };
        rig.until("the words after the picture", is_last).await;
    }
    let mut rows = rig.rows();
    rows.retain(|row| row.kind == TraceKind::Message);
    let told: Vec<&str> = rows.iter().map(|row| row.summary.as_str()).collect();
    assert_eq!(told, words);
    Read {
        answered_meanwhile,
        slowest,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_transcript_of_a_hundred_megabytes_is_read_in_pieces_and_holds_nobody() {
    let answers = a_hundred_megabytes_are_read().await.answered_meanwhile;
    assert!(answers >= 3, "only {answers} answers");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
async fn sharp_no_answer_waits_a_second_for_a_hundred_megabytes() {
    let slowest = a_hundred_megabytes_are_read().await.slowest;
    assert!(slowest < A_MOMENT, "{slowest:?}");
}

async fn answers_with_a_broken_database() -> Vec<Duration> {
    let mut rig = rig().await;
    let path = rig.home.path().join("usta.db");
    let filling: Vec<BusEvent> = (0..50)
        .map(|_| TraceEvent::new(rig.session.id, Stage::Direct, "", TraceKind::Message, "x"))
        .map(|row| row.with_summary("x".repeat(5_000)))
        .map(|row| BusEvent::Trace(Arc::new(row)))
        .collect();
    Store::open(&path).unwrap().record(&filling).unwrap();
    let store = Arc::new(Store::open(&path).unwrap());
    let recorder = spawn_recorder(store, rig.bus.record());
    rig.told("UserPromptSubmit", json!({ "prompt": "Go" }))
        .await;
    assert!(recorder.flush().await);
    for name in ["usta.db", "usta.db-wal"] {
        let file = rig.home.path().join(name);
        let length = usize::try_from(file.metadata().unwrap().len()).unwrap();
        let mut file = OpenOptions::new().write(true).open(file).unwrap();
        file.write_all(&vec![0xa5; length]).unwrap();
    }
    let mut took = Vec::new();
    for number in 0..40 {
        let call = hook("PreToolUse", bash(&format!("toolu_{number}"), "ls"));
        assert_eq!(rig.send("/notify/PreToolUse", &call).await.0, 204);
        let began = Instant::now();
        assert_eq!(rig.send("/ask/PreToolUse", &call).await.0, 204);
        took.push(began.elapsed());
    }
    took.sort_unstable();
    assert!(!recorder.flush().await, "the database is broken for real");
    rig.quiet().await;
    let commands = rig.rows();
    let commands = commands.iter().filter(|row| row.kind == TraceKind::Command);
    assert_eq!(commands.count(), 40);
    took
}

#[tokio::test(flavor = "multi_thread")]
async fn a_database_that_breaks_does_not_silence_the_bridge() {
    let took = answers_with_a_broken_database().await;
    assert!(took[took.len() / 2] < A_MOMENT, "{took:?}");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
async fn sharp_no_answer_waits_a_second_for_a_broken_database() {
    let took = answers_with_a_broken_database().await;
    assert!(took[took.len() - 1] < A_MOMENT, "{took:?}");
}
