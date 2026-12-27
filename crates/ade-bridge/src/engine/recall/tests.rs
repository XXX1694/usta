use std::sync::atomic::{AtomicU32, Ordering};

use ade_core::{EventId, TaskSession};
use tokio::time::Instant;

use super::*;

const SLOW: Duration = Duration::from_millis(2_600);
const AT_ONCE: Duration = Duration::from_millis(200);

fn one(launch: EventId) -> Vec<Joined> {
    vec![Joined {
        agent: "a1".to_owned(),
        launch,
        kind: "Explore".to_owned(),
        name: Some("porter".to_owned()),
    }]
}

#[tokio::test(flavor = "multi_thread")]
async fn a_history_that_answers_slowly_holds_a_hook_two_seconds_and_no_later_one() {
    let launch = EventId::new();
    let memory = Recalls::default();
    memory.reads_through(Arc::new(move |_| {
        std::thread::sleep(SLOW);
        Ok(one(launch))
    }));
    let mut live = Live::new(TaskSession::new("One", "", "/work"));

    let begun = Instant::now();
    live.recalls_its_crew(&memory).await;
    let first = begun.elapsed();
    assert!(first >= WAITS_FOR_THE_STORE && first < SLOW, "{first:?}");
    assert!(!live.crew.knows("a1"));

    let begun = Instant::now();
    live.recalls_its_crew(&memory).await;
    assert!(begun.elapsed() < AT_ONCE, "the next hook waited again");
    assert!(!live.crew.knows("a1"));

    tokio::time::sleep(SLOW - WAITS_FOR_THE_STORE + AT_ONCE).await;
    live.recalls_its_crew(&memory).await;
    assert_eq!(live.crew.signature("a1"), ("Explore", Some(launch)));
    assert_eq!(live.roster.found("porter"), Some("a1"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_history_that_cannot_be_read_is_asked_again_and_one_that_answered_never() {
    let launch = EventId::new();
    let asked = Arc::new(AtomicU32::new(0));
    let (counts, memory) = (Arc::clone(&asked), Recalls::default());
    memory.reads_through(Arc::new(move |_| {
        match counts.fetch_add(1, Ordering::SeqCst) {
            0 => Err(StoreError::Poisoned),
            _ => Ok(one(launch)),
        }
    }));
    let mut live = Live::new(TaskSession::new("One", "", "/work"));

    live.recalls_its_crew(&memory).await;
    assert!(!live.crew.knows("a1"));
    for _ in 0..3 {
        live.recalls_its_crew(&memory).await;
    }
    assert_eq!(live.crew.signature("a1").1, Some(launch));
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}
