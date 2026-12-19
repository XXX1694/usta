#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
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
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());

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
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());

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
