use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_core::{
    BusEvent, BusRecv, EventBus, SessionId, Stage, Store, TaskSession, TraceEvent, TraceKind,
    spawn_recorder,
};

fn trace(session_id: SessionId, summary: String) -> TraceEvent {
    TraceEvent::new(
        session_id,
        Stage::Planner,
        "Planner",
        TraceKind::Message,
        summary,
    )
}

fn summary_of(received: BusRecv) -> String {
    match received {
        BusRecv::Event(BusEvent::Trace(event)) => event.summary.clone(),
        other => panic!("expected a trace event, got {other:?}"),
    }
}

#[tokio::test]
async fn every_subscriber_receives_every_event_in_order() {
    let bus = EventBus::new(64);
    let mut subscriptions = [bus.subscribe(), bus.subscribe(), bus.subscribe()];
    assert_eq!(bus.subscriber_count(), 3);

    let session_id = SessionId::new();
    for ix in 0..10 {
        assert_eq!(
            bus.publish_trace(trace(session_id, format!("event {ix}"))),
            3
        );
    }

    for subscription in &mut subscriptions {
        for ix in 0..10 {
            assert_eq!(summary_of(subscription.recv().await), format!("event {ix}"));
        }
        assert!(subscription.try_recv().is_none());
    }
}

#[tokio::test]
async fn publishing_without_subscribers_reaches_nobody() {
    let bus = EventBus::default();
    assert_eq!(bus.subscriber_count(), 0);
    assert_eq!(bus.publish_trace(trace(SessionId::new(), "lost".into())), 0);

    let mut late = bus.subscribe();
    assert!(late.try_recv().is_none());
}

#[tokio::test]
async fn slow_subscriber_is_told_how_much_it_missed_and_recovers() {
    let bus = EventBus::new(4);
    let mut slow = bus.subscribe();
    let session_id = SessionId::new();
    for ix in 0..10 {
        bus.publish_trace(trace(session_id, format!("event {ix}")));
    }

    assert!(matches!(slow.recv().await, BusRecv::Lagged(6)));
    for ix in 6..10 {
        assert_eq!(summary_of(slow.recv().await), format!("event {ix}"));
    }
}

#[test]
fn a_listener_hears_every_event_at_once_until_it_is_dropped() {
    let bus = EventBus::new(4);
    let told = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&told);
    let listening = bus.listen(move |event| {
        if let BusEvent::Trace(event) = event {
            heard.lock().unwrap().push(event.summary.clone());
        }
    });
    let session = SessionId::new();
    for ix in 0..100 {
        bus.publish_trace(trace(session, format!("event {ix}")));
        assert_eq!(told.lock().unwrap().len(), ix + 1);
    }
    assert_eq!(told.lock().unwrap()[99], "event 99");
    drop(listening);
    bus.publish_trace(trace(session, "unheard".to_owned()));
    assert_eq!(told.lock().unwrap().len(), 100);
}

#[tokio::test]
async fn a_queue_keeps_what_it_wants_however_many_events_there_are() {
    let bus = EventBus::new(4);
    let mut queue = bus.queue(|event| matches!(event, BusEvent::Trace(_)));
    let session = SessionId::new();
    for ix in 0..10_000 {
        bus.publish_trace(trace(session, format!("event {ix}")));
        bus.publish_project_removed(ade_core::ProjectId::new());
    }
    for ix in 0..10_000 {
        let Some(BusEvent::Trace(event)) = queue.recv().await else {
            panic!("event {ix} is missing");
        };
        assert_eq!(event.summary, format!("event {ix}"));
    }
    assert!(queue.try_recv().is_none());
}

#[tokio::test]
async fn subscription_reports_closed_after_the_bus_is_dropped() {
    let bus = EventBus::new(8);
    let mut subscription = bus.subscribe();
    bus.publish_trace(trace(SessionId::new(), "last".into()));
    drop(bus);

    assert_eq!(summary_of(subscription.recv().await), "last");
    assert!(matches!(subscription.recv().await, BusRecv::Closed));
    assert!(matches!(subscription.try_recv(), Some(BusRecv::Closed)));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recorder_persists_everything_published_on_the_bus() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let bus = EventBus::new(1024);
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());

    let session = TaskSession::new("Recorded", "prompt", "/tmp/project");
    bus.publish_session(session.clone());
    for ix in 0..500 {
        bus.publish_trace(trace(session.id, format!("event {ix}")));
    }
    drop(bus);

    tokio::time::timeout(Duration::from_secs(10), recorder.finished())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(store.session(session.id).unwrap(), Some(session.clone()));
    assert_eq!(store.trace_event_count(session.id).unwrap(), 500);
    let stored = store.trace_events(session.id).unwrap();
    assert_eq!(stored.first().unwrap().summary, "event 0");
    assert_eq!(stored.last().unwrap().summary, "event 499");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flush_returns_once_everything_published_before_it_is_stored() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let bus = EventBus::new(1024);
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());

    let session = TaskSession::new("Flushed", "prompt", "/tmp/project");
    bus.publish_session(session.clone());
    for ix in 0..300 {
        bus.publish_trace(trace(session.id, format!("event {ix}")));
    }
    let flushed = tokio::time::timeout(Duration::from_secs(10), recorder.flush())
        .await
        .unwrap();
    assert!(flushed);
    assert_eq!(store.trace_event_count(session.id).unwrap(), 300);

    bus.publish_trace(trace(session.id, "one more".to_owned()));
    assert!(recorder.flush().await);
    assert_eq!(store.trace_event_count(session.id).unwrap(), 301);

    drop(bus);
    let task = recorder.finished();
    tokio::time::timeout(Duration::from_secs(10), task)
        .await
        .unwrap()
        .unwrap();
}

fn refuse(path: &std::path::Path, condition: &str) -> rusqlite::Connection {
    let other = rusqlite::Connection::open(path).unwrap();
    other
        .execute_batch(&format!(
            "CREATE TRIGGER refuse BEFORE INSERT ON trace_events WHEN {condition}
             BEGIN SELECT RAISE(ABORT, 'refused'); END;"
        ))
        .unwrap();
    other
}

fn summaries(store: &Store, session: SessionId) -> Vec<String> {
    store
        .trace_events(session)
        .unwrap()
        .into_iter()
        .map(|event| event.summary.clone())
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn events_that_could_not_be_written_are_kept_and_written_later_in_order() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&path).unwrap());
    let other = refuse(&path, "1");
    let bus = EventBus::new(1024);
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());
    let session = SessionId::new();

    bus.publish_trace(trace(session, "first".to_owned()));
    assert!(!recorder.flush().await);
    other.execute_batch("DROP TRIGGER refuse;").unwrap();
    bus.publish_trace(trace(session, "second".to_owned()));
    assert!(recorder.flush().await);

    assert_eq!(summaries(&store, session), ["first", "second"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_event_the_store_refuses_does_not_hold_back_or_take_down_the_others() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&path).unwrap());
    let _other = refuse(&path, "NEW.summary = 'poison'");
    let bus = EventBus::new(1024);
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());
    let session = SessionId::new();

    for summary in ["before", "poison", "after"] {
        bus.publish_trace(trace(session, summary.to_owned()));
    }
    drop(bus);
    tokio::time::timeout(Duration::from_secs(20), recorder.finished())
        .await
        .unwrap()
        .unwrap();

    let told = "A part of this chat is not saved";
    assert_eq!(summaries(&store, session), ["before", "after", told]);
}

#[tokio::test]
async fn a_queue_does_not_hear_its_owner_and_everybody_else_does() {
    let bus = EventBus::new(64);
    let (mut own, mut other) = (bus.queue(|_| true), bus.queue(|_| true));
    let mut subscription = bus.subscribe();
    let owner = bus.not_heard_by(&own);
    let session_id = SessionId::new();

    owner.publish_trace(trace(session_id, "of the owner".into()));
    bus.publish_trace(trace(session_id, "of another".into()));

    let heard = |event: Option<BusEvent>| summary_of(BusRecv::Event(event.unwrap()));
    assert_eq!(heard(own.try_recv()), "of another");
    assert!(own.try_recv().is_none());
    assert_eq!(heard(other.try_recv()), "of the owner");
    assert_eq!(heard(other.try_recv()), "of another");
    assert_eq!(summary_of(subscription.recv().await), "of the owner");
    assert_eq!(summary_of(subscription.recv().await), "of another");
}
