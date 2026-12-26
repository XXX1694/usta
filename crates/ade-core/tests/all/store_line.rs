use std::sync::Arc;
use std::time::Instant;

use ade_core::{BusEvent, LineOfWork, Packing, Store, TaskSession, time};

use crate::line_of_work::{Tale, drawn};

fn kept(store: &Store, tale: &Tale) {
    let mut session = TaskSession::new("Shop", "", "/work/shop");
    session.id = tale.session;
    session.updated_at = tale.events.last().unwrap().started_at;
    store.upsert_session(&session).unwrap();
    let events = tale.events.iter().cloned();
    let told: Vec<_> = events
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect();
    store.record(&told).unwrap();
}

fn told(requests: usize, commands: usize) -> Tale {
    let mut tale = Tale::begins();
    for number in 0..requests {
        tale.asks(&format!("Step {number}"));
        for run in 0..commands {
            tale.runs(&format!("ls {run}"), &"a file\n".repeat(200));
        }
        tale.edits("lib/cart.rs", 3, 1);
        tale.edits("lib/total.rs", 1, 0);
        tale.checks("tests", number % 7 != 3);
    }
    tale
}

#[test]
fn a_line_from_the_store_is_the_line_that_was_heard() {
    let store = Store::open_in_memory().unwrap();
    let mut tale = told(8, 2);
    let before = tale.goes_back(tale.asked_at(5));
    tale.asks("Another way");
    tale.runs("git commit -m x", "[main 1b00913] feat: coupons");
    tale.goes_back(before);
    kept(&store, &tale);

    let heard = tale.line();
    let read = store.line_of(tale.session).unwrap();
    assert_eq!(drawn(&read), drawn(&heard));
    assert!(drawn(&read).contains('x'), "{}", drawn(&read));
    let facts = |line: &LineOfWork| -> Vec<_> {
        let requests = line.requests().iter();
        requests
            .map(|it| {
                let commit = it.commit().map(|words| words.map(str::to_owned));
                (it.id, it.words.clone(), it.change(), it.said(), commit)
            })
            .collect()
    };
    assert_eq!(facts(&read), facts(&heard));

    let mut packing = Packing::default();
    while store.pack_old_details(time::now(), &mut packing).unwrap() {}
    assert!(packing.events > 0);
    assert_eq!(facts(&store.line_of(tale.session).unwrap()), facts(&heard));
}

#[test]
fn a_session_without_requests_has_no_line() {
    let store = Store::open_in_memory().unwrap();
    let mut tale = Tale::begins();
    tale.runs("ls", "");
    kept(&store, &tale);
    let line = store.line_of(tale.session).unwrap();
    assert!(line.requests().is_empty());
}

#[test]
fn the_commits_of_a_session_are_its_own() {
    let store = Store::open_in_memory().unwrap();
    let (mine, other) = (Tale::begins().session, Tale::begins().session);
    store.keep_commit(mine, "one").unwrap();
    store.keep_commit(other, "two").unwrap();
    assert_eq!(store.commits_of(mine).unwrap(), ["one"]);
}

#[test]
fn a_long_session_is_read_in_a_moment() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let tale = told(200, 97);
    kept(&store, &tale);
    let began = Instant::now();
    let line = store.line_of(tale.session).unwrap();
    let took = began.elapsed();
    let began = Instant::now();
    let signs = drawn(&line);
    println!(
        "{} events: a line of {} requests in {took:?}, its signs in {:?}",
        tale.events.len(),
        signs.len(),
        began.elapsed()
    );
    assert_eq!(signs.len(), 200);
}
