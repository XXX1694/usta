use std::collections::BTreeMap;
use std::env;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use ade_core::{Packing, Store, TraceEvent, TraceKind, time};
use chrono::TimeDelta;

const MEASURED: &str = "USTA_MEASURED_STORE";
const PAGE: usize = 200;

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
    let given = store.give_space_back(&packing).unwrap();
    println!(
        "given back {given} in {:?}: {:?}",
        began.elapsed(),
        store.size(now).unwrap()
    );
    let mut pages = Vec::new();
    for session in store.sessions().unwrap() {
        let began = Instant::now();
        let ending = store.ending(session.id, PAGE).unwrap();
        let took = began.elapsed();
        let page = ending.page.events.len();
        let whole = store.trace_events(session.id).unwrap();
        assert_eq!(
            whole.len() as u64,
            store.trace_event_count(session.id).unwrap()
        );
        pages.push((whole.len(), page, ending.crew.len(), took));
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
