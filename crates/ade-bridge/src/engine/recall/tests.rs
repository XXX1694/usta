use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::task::Poll;

use ade_core::{EventId, TaskSession};

use super::*;

const A_MOMENT: Duration = Duration::from_millis(1);

fn one(launch: EventId) -> Vec<Joined> {
    vec![Joined {
        agent: "a1".to_owned(),
        launch,
        kind: "Explore".to_owned(),
        name: Some("porter".to_owned()),
    }]
}

struct Held {
    memory: Recalls,
    lets_go: Sender<()>,
    asked: Arc<AtomicU32>,
}

fn held_until_let_go(launch: EventId) -> Held {
    let (lets_go, waits) = channel();
    let (waits, asked) = (Mutex::new(waits), Arc::new(AtomicU32::new(0)));
    let (counts, memory) = (Arc::clone(&asked), Recalls::default());
    memory.reads_through(Arc::new(move |_| {
        counts.fetch_add(1, Ordering::SeqCst);
        let waits = waits.lock().map_err(|_| StoreError::Poisoned)?;
        waits.recv().map_err(|_| StoreError::Poisoned)?;
        Ok(one(launch))
    }));
    Held {
        memory,
        lets_go,
        asked,
    }
}

async fn is_over(hook: &mut Pin<&mut impl Future<Output = ()>>) -> bool {
    poll_fn(|cx| Poll::Ready(hook.as_mut().poll(cx).is_ready())).await
}

async fn has_answered(live: &Live) {
    while !matches!(&live.recall, Recall::Asked(asked) if asked.is_finished()) {
        tokio::task::yield_now().await;
    }
}

#[tokio::test(start_paused = true)]
async fn a_history_that_answers_slowly_holds_a_hook_two_seconds_and_no_later_one() {
    let launch = EventId::new();
    let held = held_until_let_go(launch);
    let mut live = Live::new(TaskSession::new("One", "", "/work"));
    {
        let mut first = pin!(live.recalls_its_crew(&held.memory));
        assert!(!is_over(&mut first).await);
        tokio::time::advance(WAITS_FOR_THE_STORE - A_MOMENT).await;
        assert!(!is_over(&mut first).await, "it gave up too early");
        tokio::time::advance(A_MOMENT).await;
        assert!(is_over(&mut first).await, "it waits for longer");
    }
    assert!(!live.crew.knows("a1"));
    {
        let mut next = pin!(live.recalls_its_crew(&held.memory));
        assert!(is_over(&mut next).await, "the next hook waited again");
    }
    assert!(!live.crew.knows("a1"));

    held.lets_go.send(()).unwrap();
    has_answered(&live).await;
    live.recalls_its_crew(&held.memory).await;
    assert_eq!(live.crew.signature("a1"), ("Explore", Some(launch)));
    assert_eq!(live.roster.found("porter"), Some("a1"));
    assert_eq!(held.asked.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn a_wait_that_was_cut_short_is_asked_for_again() {
    let launch = EventId::new();
    let held = held_until_let_go(launch);
    let mut live = Live::new(TaskSession::new("One", "", "/work"));
    {
        let mut cut = pin!(live.recalls_its_crew(&held.memory));
        assert!(!is_over(&mut cut).await);
    }
    for _ in 0..2 {
        held.lets_go.send(()).unwrap();
    }

    live.recalls_its_crew(&held.memory).await;
    assert_eq!(live.crew.signature("a1").1, Some(launch));
    assert_eq!(held.asked.load(Ordering::SeqCst), 2);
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
