#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

pub mod crew;
pub mod rows;
pub mod turn;

use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    ActivityItem, BusEvent, BusRecv, BusSubscription, DemoFeed, EventBus, Project, SessionId,
    TaskSession, TraceEvent, TraceKind, TracePayload,
};
use tokio::time::{Instant, timeout_at};

pub async fn collect(subscription: &mut BusSubscription, simulated: Duration) -> Vec<BusEvent> {
    let deadline = Instant::now() + simulated;
    let mut events = Vec::new();
    loop {
        match timeout_at(deadline, subscription.recv()).await {
            Ok(BusRecv::Event(event)) => events.push(event),
            Ok(BusRecv::Lagged(skipped)) => panic!("test subscriber lagged by {skipped}"),
            Ok(BusRecv::Closed) | Err(_) => return events,
        }
    }
}

pub async fn feed(simulated: Duration) -> Vec<BusEvent> {
    let bus = EventBus::new(1 << 16);
    let mut subscription = bus.subscribe();
    let player = tokio::spawn(DemoFeed::new(bus).run());
    let events = collect(&mut subscription, simulated).await;
    player.abort();
    events
}

pub fn projects(events: &[BusEvent]) -> Vec<Arc<Project>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Project(project) => Some(Arc::clone(project)),
            _ => None,
        })
        .collect()
}

pub fn sessions(events: &[BusEvent]) -> Vec<Arc<TaskSession>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Session(session) => Some(Arc::clone(session)),
            _ => None,
        })
        .collect()
}

pub fn activities(events: &[BusEvent]) -> Vec<Arc<ActivityItem>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Activity(item) => Some(Arc::clone(item)),
            _ => None,
        })
        .collect()
}

pub fn traces(events: &[BusEvent]) -> Vec<Arc<TraceEvent>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Trace(trace) => Some(Arc::clone(trace)),
            _ => None,
        })
        .collect()
}

pub fn session_titled(events: &[BusEvent], title: &str) -> SessionId {
    sessions(events)
        .iter()
        .find(|session| session.title == title)
        .unwrap()
        .id
}

pub fn texts(events: &[BusEvent], session: SessionId) -> Vec<String> {
    traces(events)
        .into_iter()
        .filter(|trace| trace.session_id == session && trace.kind == TraceKind::Message)
        .map(|trace| match &trace.payload {
            TracePayload::Text { text } => text.clone(),
            other => panic!("agent text without a text payload: {other:?}"),
        })
        .collect()
}

pub async fn wait_for(
    subscription: &mut BusSubscription,
    seen: &mut Vec<BusEvent>,
    mut found: impl FnMut(&BusEvent) -> bool,
) {
    loop {
        match subscription.recv().await {
            BusRecv::Event(event) => {
                let hit = found(&event);
                seen.push(event);
                if hit {
                    return;
                }
            }
            other => panic!("bus stopped while waiting: {other:?}"),
        }
    }
}
