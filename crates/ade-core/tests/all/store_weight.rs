use std::collections::BTreeMap;
use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    BusEvent, Packing, Stage, Store, TaskSession, TraceEvent, TraceKind, TracePayload, time,
};
use chrono::TimeDelta;

const MEASURED: &str = "USTA_MEASURED_STORE";
const PAGE: usize = 300;

#[derive(Default)]
struct Weight {
    events: usize,
    bytes: usize,
    heavy: usize,
    of_the_heavy: usize,
}

fn everything(store: &Store) -> Vec<Vec<TraceEvent>> {
    let sessions = store.sessions().unwrap();
    let read = sessions.iter().map(|it| store.trace_events(it.id).unwrap());
    read.collect()
}

#[test]
#[ignore = "measures the copy of a real store that USTA_MEASURED_STORE names, and prints numbers only"]
fn what_weighs_in_a_real_store() {
    let file = PathBuf::from(env::var_os(MEASURED).expect(MEASURED));
    let began = Instant::now();
    let store = Store::open(&file).unwrap();
    let before = everything(&store);
    println!(
        "opened in {:?}, {} bytes",
        began.elapsed(),
        file.metadata().unwrap().len()
    );
    let mut kinds: BTreeMap<&str, Weight> = BTreeMap::new();
    let mut sessions = Vec::new();
    for session in store.sessions().unwrap() {
        let began = Instant::now();
        let events = store.trace_events(session.id).unwrap();
        let took = began.elapsed();
        let mut whole = 0;
        for event in &events {
            let bytes = serde_json::to_string(&event.payload).unwrap().len();
            whole += bytes;
            let weight = kinds.entry(TraceKind::label(event.kind)).or_default();
            weight.events += 1;
            weight.bytes += bytes;
            if bytes >= 512 {
                weight.heavy += 1;
                weight.of_the_heavy += bytes;
            }
        }
        let prompts = events
            .iter()
            .filter(|event| event.kind == TraceKind::Prompt);
        sessions.push((events.len(), whole, prompts.count(), took));
    }
    sessions.sort_by_key(|(events, ..)| std::cmp::Reverse(*events));
    println!(
        "{} sessions; events, bytes, prompts, read in:",
        sessions.len()
    );
    for (events, bytes, prompts, took) in sessions.iter().take(12) {
        println!("  {events:6} {bytes:10} {prompts:4} {took:?}");
    }
    let mut packing = Packing::default();
    let now = time::now() + TimeDelta::days(31);
    let (mut slowest, mut batches, began) = (Duration::ZERO, 0, Instant::now());
    loop {
        let batch = Instant::now();
        if !store.pack_old_details(now, &mut packing).unwrap() {
            break;
        }
        slowest = slowest.max(batch.elapsed());
        batches += 1;
    }
    println!(
        "packed as if all were old: {} events, {} to {} bytes, {batches} batches in {:?}, slowest {slowest:?}",
        packing.events,
        packing.before,
        packing.after,
        began.elapsed()
    );
    let began = Instant::now();
    let given = store.give_space_back().unwrap();
    println!(
        "given back {given} in {:?}: {:?}",
        began.elapsed(),
        store.size(now).unwrap()
    );
    let mut pages = Vec::new();
    for session in store.sessions().unwrap() {
        let began = Instant::now();
        let last = store.last_page(session.id, PAGE).unwrap();
        let took = began.elapsed();
        let page = last.page.events.len();
        let whole = store.trace_events(session.id).unwrap();
        assert_eq!(
            whole.len() as u64,
            store.trace_event_count(session.id).unwrap()
        );
        pages.push((whole.len(), page, last.crew.len(), took));
    }
    pages.sort_by_key(|(events, ..)| std::cmp::Reverse(*events));
    println!("opening: events, on the page, for the team, in:");
    for (events, page, crew, took) in &pages {
        println!("  {events:6} {page:6} {crew:6} {took:?}");
    }
    let after = everything(&store);
    assert!(before == after, "every event reads as before");
    println!("kind: events, bytes, of 512 bytes and more: events, bytes");
    for (kind, weight) in &kinds {
        println!(
            "  {kind:12} {:6} {:10} {:6} {:10}",
            weight.events, weight.bytes, weight.heavy, weight.of_the_heavy
        );
    }
}

#[test]
#[ignore = "measures a made up session of 20 000 events, 90 MB"]
fn how_long_a_long_session_takes_to_open() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let mut session = TaskSession::new("Long", "", "/work/shop");
    session.updated_at = time::now() - TimeDelta::days(40);
    store.upsert_session(&session).unwrap();
    let from = time::now() - TimeDelta::days(50);
    let events: Vec<_> = (0..20_000_i64)
        .map(|number| {
            let (kind, payload) = match number % 40 {
                0 => (
                    TraceKind::Prompt,
                    TracePayload::Text {
                        text: format!("task {number}"),
                    },
                ),
                1 | 20 => (
                    TraceKind::Message,
                    TracePayload::Text {
                        text: "so".repeat(200),
                    },
                ),
                _ => (
                    TraceKind::Command,
                    TracePayload::Command {
                        command: format!("make {number}"),
                        exit_code: Some(0),
                        output: format!("{number} compiled a crate of many\n").repeat(150),
                    },
                ),
            };
            let at = from + TimeDelta::seconds(number);
            let event = TraceEvent::new(session.id, Stage::Direct, "", kind, "x");
            let event = event.with_payload(payload).with_timestamps(at, Some(at));
            BusEvent::Trace(Arc::new(event))
        })
        .collect();
    events
        .chunks(256)
        .for_each(|some| store.record(some).unwrap());
    let times = |what: &str| {
        let began = Instant::now();
        let whole = store.trace_events(session.id).unwrap().len();
        let took = began.elapsed();
        let began = Instant::now();
        let last = store.last_page(session.id, PAGE).unwrap().page;
        let (opened, page) = (began.elapsed(), last.events.len());
        let began = Instant::now();
        let before = store
            .page_before(session.id, last.begins_at.unwrap(), PAGE)
            .unwrap();
        let (back, earlier) = (began.elapsed(), before.events.len());
        let size = store.size(time::now()).unwrap().history;
        println!(
            "{what}: {size} bytes; all {whole} events in {took:?}, the last {page} in {opened:?}, {earlier} before them in {back:?}"
        );
    };
    times("as written");
    let mut packing = Packing::default();
    let began = Instant::now();
    while store.pack_old_details(time::now(), &mut packing).unwrap() {}
    let packed = began.elapsed();
    let began = Instant::now();
    store.give_space_back().unwrap();
    println!("packed in {packed:?}, given back in {:?}", began.elapsed());
    times("packed");
}

#[test]
#[ignore = "measures how long leaving waits for the space of a store of 400 MB to be given back"]
fn how_long_leaving_waits_for_a_vacuum() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    Store::open(&file).unwrap();
    let blobs = |table: &str, megabytes: u32| {
        format!(
            "CREATE TABLE {table} (words); \
             WITH RECURSIVE every(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM every \
             WHERE n < {megabytes}) INSERT INTO {table} SELECT randomblob(1000000) FROM every;"
        )
    };
    let raw = rusqlite::Connection::open(&file).unwrap();
    raw.execute_batch(&blobs("kept", 400)).unwrap();
    for after in [
        0, 200, 400, 500, 600, 700, 800, 900, 1_000, 1_100, 1_200, 1_400, 1_600, 1_800,
    ] {
        raw.execute_batch(&blobs("gone", 60)).unwrap();
        raw.execute_batch("DROP TABLE gone").unwrap();
        let store = Store::open(&file).unwrap();
        std::thread::scope(|scope| {
            let given = scope.spawn(|| {
                let begun = Instant::now();
                (store.give_space_back().unwrap(), begun.elapsed())
            });
            std::thread::sleep(std::time::Duration::from_millis(after));
            store.tidies_no_more();
            let asked = Instant::now();
            store.schema_version().unwrap();
            let waited = asked.elapsed();
            let (given, whole) = given.join().unwrap();
            println!(
                "leaving after {after} ms: waited {waited:?}, given back: {given} in {whole:?}"
            );
        });
        let state: String = raw
            .query_row("PRAGMA quick_check", [], |row| row.get(0))
            .unwrap();
        assert_eq!(state, "ok");
    }
}
