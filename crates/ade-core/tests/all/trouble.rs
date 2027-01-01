use std::fs;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    BusEvent, BusRecv, BusSubscription, EventBus, Recorder, SessionId, Stage, Store, TraceEvent,
    TraceKind, TracePayload, spawn_recorder,
};
use rusqlite::Connection;

const LONGER_THAN_SQLITE_WAITS: Duration = Duration::from_millis(5_600);
const MEBIBYTE: usize = 1024 * 1024;
const MOST_KEPT: usize = 256 * MEBIBYTE;
const A_QUARTER_OF_A_GIGABYTE_TAKES: Duration = Duration::from_secs(120);
const A_BATCH_MAY_TAKE: Duration = Duration::from_secs(60);
const LOOKS_AGAIN: Duration = Duration::from_millis(50);
const UNSAVED: &str = "A part of this chat is not saved";

fn note(session: SessionId, number: usize) -> TraceEvent {
    let summary = format!("event {number}");
    TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::Message,
        summary,
    )
}

fn heavy(session: SessionId, number: usize, bytes: usize) -> TraceEvent {
    note(session, number).with_payload(TracePayload::Text {
        text: "x".repeat(bytes),
    })
}

fn numbers(connection: &Connection) -> Vec<usize> {
    connection
        .prepare("SELECT summary FROM trace_events WHERE summary != ?1 ORDER BY rowid")
        .unwrap()
        .query_map([UNSAVED], |row| row.get::<_, String>(0))
        .unwrap()
        .map(|summary| {
            let summary = summary.unwrap();
            summary.trim_start_matches("event ").parse().unwrap()
        })
        .collect()
}

fn assert_each_in_order(found: &[usize], wanted: std::ops::Range<usize>) {
    let odd = found.iter().zip(wanted.clone()).find(|(a, b)| **a != *b);
    assert_eq!(odd, None, "the first one out of order");
    assert_eq!(found.len(), wanted.len());
}

async fn stored(recorder: &Recorder) {
    stored_within(A_BATCH_MAY_TAKE, recorder).await;
}

async fn stored_within(a_step_may_take: Duration, recorder: &Recorder) {
    let writes = recorder.writes();
    let (mut left, mut moved) = (writes.unsaved(), Instant::now());
    loop {
        let mut asked = std::pin::pin!(recorder.flush());
        let is_stored = loop {
            let told = tokio::time::timeout(LOOKS_AGAIN, asked.as_mut()).await;
            let now = writes.unsaved();
            if now != left {
                (left, moved) = (now, Instant::now());
            }
            assert!(
                moved.elapsed() < a_step_may_take,
                "everything is stored once the database works again, {left} lines stand"
            );
            if let Ok(is_stored) = told {
                break is_stored;
            }
        };
        if is_stored {
            return;
        }
        tokio::time::sleep(LOOKS_AGAIN).await;
    }
}

async fn ends_well(bus: EventBus, recorder: Recorder) {
    drop(bus);
    tokio::time::timeout(Duration::from_secs(12), recorder.finished())
        .await
        .expect("the recorder ends with the bus")
        .expect("the recorder did not panic");
}

fn heard_by(other: &mut BusSubscription) -> usize {
    let mut heard = 0;
    while let Some(received) = other.try_recv() {
        assert!(matches!(received, BusRecv::Event(BusEvent::Trace(_))));
        heard += 1;
    }
    heard
}

fn a_filled_database(path: &Path) {
    let store = Store::open(path).unwrap();
    let session = SessionId::new();
    let events: Vec<BusEvent> = (0..400)
        .map(|number| BusEvent::Trace(Arc::new(heavy(session, number, 2_000))))
        .collect();
    store.record(&events).unwrap();
}

fn refused_and_left_alone(path: &Path) {
    let before = fs::read(path).unwrap();
    let error = Store::open(path).unwrap_err().to_string();
    assert!(error.contains(&path.display().to_string()), "{error}");
    assert!(fs::read(path).unwrap() == before, "the file was changed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_database_held_by_another_program_for_long_costs_no_event_and_no_order() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&path).unwrap());
    let bus = EventBus::default();
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());
    let holder = Connection::open(&path).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE;").unwrap();

    let session = SessionId::new();
    let began = Instant::now();
    let mut sent = 0;
    let mut longest = Duration::ZERO;
    while began.elapsed() < LONGER_THAN_SQLITE_WAITS {
        let publishing = Instant::now();
        for _ in 0..100 {
            assert_eq!(bus.publish_trace(note(session, sent)), 1);
            sent += 1;
        }
        longest = longest.max(publishing.elapsed());
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(sent > EventBus::DEFAULT_CAPACITY, "{sent}");
    assert!(longest < Duration::from_millis(500), "{longest:?}");

    holder.execute_batch("ROLLBACK;").unwrap();
    stored(&recorder).await;
    assert_each_in_order(&numbers(&holder), 0..sent);
    ends_well(bus, recorder).await;
}

#[test]
fn a_file_that_is_no_database_is_named_and_left_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let noise: Vec<u8> = (0..40_000_u32)
        .map(|at| at.wrapping_mul(2_654_435_761).to_le_bytes()[3])
        .collect();
    for content in [b"my notes".as_slice(), &noise] {
        fs::write(&path, content).unwrap();
        refused_and_left_alone(&path);
    }
}

#[test]
fn a_database_cut_in_the_middle_is_named_and_left_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    a_filled_database(&path);
    let whole = fs::read(&path).unwrap();
    assert!(whole.len() > 400_000);
    let page = 4_096;
    for kept in [whole.len() / 2 / page * page, whole.len() / 2 + 777, 300] {
        fs::write(&path, &whole[..kept]).unwrap();
        refused_and_left_alone(&path);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_database_that_breaks_while_in_use_costs_events_and_nothing_else() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    a_filled_database(&path);
    let store = Arc::new(Store::open(&path).unwrap());
    let bus = EventBus::default();
    let mut other = bus.subscribe();
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());
    let session = SessionId::new();
    bus.publish_trace(note(session, 0));
    stored(&recorder).await;

    for name in ["usta.db", "usta.db-wal"] {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .open(folder.path().join(name))
            .unwrap();
        let length = file.metadata().unwrap().len();
        file.set_len(0).unwrap();
        file.seek(SeekFrom::Start(0)).unwrap();
        let noise = vec![0xa5; usize::try_from(length).unwrap()];
        file.write_all(&noise).unwrap();
    }

    for _ in 0..3 {
        for number in 1..101 {
            assert_eq!(bus.publish_trace(heavy(session, number, 5_000)), 2);
        }
        let answered = tokio::time::timeout(Duration::from_secs(2), recorder.flush()).await;
        assert_eq!(
            answered,
            Ok(false),
            "the recorder is there and tells the loss"
        );
    }
    assert_eq!(heard_by(&mut other), 301);
    assert!(
        Store::open(&path).is_err(),
        "a broken file is not started over"
    );
}

struct FullDisk {
    folder: tempfile::TempDir,
    store: Arc<Store>,
    limiter: Connection,
}

impl FullDisk {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let shared = format!("file:{}/usta.db?cache=shared", folder.path().display());
        let store = Arc::new(Store::open(Path::new(&shared)).unwrap());
        let limiter = Connection::open(&shared).unwrap();
        let disk = Self {
            folder,
            store,
            limiter,
        };
        let pages: i64 = disk
            .limiter
            .pragma_query_value(None, "page_count", |row| row.get(0))
            .unwrap();
        disk.allow(pages);
        disk
    }

    fn allow(&self, pages: i64) {
        self.limiter
            .query_row(&format!("PRAGMA max_page_count = {pages}"), [], |_| Ok(()))
            .unwrap();
    }

    fn has_room_again(&self) {
        self.allow(1_000_000);
    }

    fn numbers(&self) -> Vec<usize> {
        numbers(&Connection::open(self.folder.path().join("usta.db")).unwrap())
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_disk_that_gets_room_again_has_lost_nothing() {
    let disk = FullDisk::new();
    let bus = EventBus::default();
    let recorder = spawn_recorder(Arc::clone(&disk.store), bus.record());
    let session = SessionId::new();
    for number in 0..600 {
        bus.publish_trace(heavy(session, number, 9_000));
        if number % 100 == 0 {
            assert!(!recorder.flush().await, "nothing fits");
        }
    }
    assert_eq!(disk.numbers(), [0_usize; 0]);

    disk.has_room_again();
    stored(&recorder).await;
    assert_each_in_order(&disk.numbers(), 0..600);
    ends_well(bus, recorder).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beyond_what_is_kept_in_memory_the_oldest_events_are_lost_and_the_chat_says_so() {
    let disk = FullDisk::new();
    let bus = EventBus::default();
    let mut told = bus.queue(|event| match event {
        BusEvent::Trace(row) => row.summary == UNSAVED,
        _ => false,
    });
    let recorder = spawn_recorder(Arc::clone(&disk.store), bus.record());
    let session = SessionId::new();
    let sent = 300;
    for number in 0..sent {
        bus.publish_trace(heavy(session, number, MEBIBYTE));
        assert!(!recorder.flush().await, "nothing fits");
    }

    disk.has_room_again();
    stored_within(A_QUARTER_OF_A_GIGABYTE_TAKES, &recorder).await;
    let kept = disk.numbers();
    assert!(kept.len() * MEBIBYTE <= MOST_KEPT, "{}", kept.len());
    assert!(kept.len() * MEBIBYTE > MOST_KEPT / 2, "{}", kept.len());
    assert_each_in_order(&kept, sent - kept.len()..sent);

    let Some(BusEvent::Trace(row)) = told.recv().await else {
        panic!("the loss is not told");
    };
    let TracePayload::Text { text } = &row.payload else {
        panic!("without words");
    };
    let lost = format!("could not save {} lines", sent - kept.len());
    assert!(text.contains(&lost), "{text}");
    ends_well(bus, recorder).await;
    let saved = disk.store.trace_events(session).unwrap();
    assert!(saved.iter().any(|saved| saved.id == row.id), "and is kept");
}
