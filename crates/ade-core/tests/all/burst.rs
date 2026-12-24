use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use ade_core::{
    EventBus, Stage, Store, TaskSession, TraceEvent, TraceKind, TracePayload, spawn_recorder,
};
use rusqlite::Connection;

const EVENTS: usize = 100_000;
const SESSIONS: usize = 20;
const STANDS_STILL: Duration = Duration::from_millis(1_500);
const EACH_WRITE_WAITS: Duration = Duration::from_millis(15);
const LETS_GO_FOR: Duration = Duration::from_millis(4);
const PATIENCE: Duration = Duration::from_secs(120);

struct SlowDisk {
    is_over: Arc<AtomicBool>,
    holder: Option<JoinHandle<()>>,
}

impl SlowDisk {
    fn under(file: PathBuf) -> Self {
        let is_over = Arc::new(AtomicBool::new(false));
        let over = Arc::clone(&is_over);
        let (tell, holds) = std::sync::mpsc::channel();
        let holder = std::thread::spawn(move || {
            let other = Connection::open(file).unwrap();
            let hold = |time: Duration| {
                if other.execute_batch("BEGIN IMMEDIATE").is_ok() {
                    let _ = tell.send(());
                    std::thread::sleep(time);
                    other.execute_batch("ROLLBACK").unwrap();
                }
                std::thread::sleep(LETS_GO_FOR);
            };
            hold(STANDS_STILL);
            while !over.load(Ordering::SeqCst) {
                hold(EACH_WRITE_WAITS);
            }
        });
        holds.recv().unwrap();
        Self {
            is_over,
            holder: Some(holder),
        }
    }
}

impl Drop for SlowDisk {
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::SeqCst);
        if let Some(holder) = self.holder.take() {
            let _ = holder.join();
        }
    }
}

fn count(file: &Path) -> usize {
    let found: i64 = Connection::open(file)
        .unwrap()
        .query_row("SELECT count(*) FROM trace_events", [], |row| row.get(0))
        .unwrap();
    usize::try_from(found).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hundred_thousand_events_at_once_are_all_written_by_a_slow_disk() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&file).unwrap());
    let bus = EventBus::new(8_192);
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());
    let mut sessions: Vec<TaskSession> = (0..SESSIONS)
        .map(|number| TaskSession::new(format!("Session {number}"), "", "/work"))
        .collect();
    let disk = SlowDisk::under(file.clone());

    let began = Instant::now();
    for number in 0..EVENTS {
        let session = &mut sessions[number % SESSIONS];
        let row = TraceEvent::new(
            session.id,
            Stage::Direct,
            "claude",
            TraceKind::Message,
            format!("line {number}"),
        )
        .with_payload(TracePayload::Text {
            text: format!("{number:0300}"),
        });
        bus.publish_trace(row);
        if (number / SESSIONS).is_multiple_of(50) {
            session.activity = Some(format!("line {number}"));
            session.touch();
            bus.publish_session(session.clone());
        }
    }
    let published = began.elapsed();
    let written = tokio::time::timeout(PATIENCE, recorder.flush()).await;
    println!(
        "published in {published:?}, written in {:?}",
        began.elapsed()
    );
    assert_eq!(written, Ok(true));
    drop(disk);

    assert_eq!(count(&file), EVENTS);
    for session in &sessions {
        assert_eq!(store.session(session.id).unwrap().as_ref(), Some(session));
        let rows = store.trace_events(session.id).unwrap();
        assert_eq!(rows.len(), EVENTS / SESSIONS);
    }
}
