use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, BusRecv, Crossing, EventBus, Project, SessionId, Stage, TaskSession, TraceEvent,
    TraceKind, UserReply, Way, wire,
};

const PATIENCE: Duration = Duration::from_secs(10);
const SOON: Duration = Duration::from_millis(100);

fn line(text: &str) -> TraceEvent {
    let session = SessionId::new();
    TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Message, text)
}

fn reply() -> UserReply {
    UserReply::AnsweredInTerminal {
        session_id: SessionId::new(),
    }
}

fn joined(first: &EventBus, second: &EventBus) {
    let mut ours = first.crossing(Way::ToAWindow);
    let mut theirs = second.crossing(Way::ToTheHost);
    let (here, there) = (ours.arrives(), theirs.arrives());
    tokio::spawn(async move {
        loop {
            tokio::select! {
                told = ours.leaves() => match told {
                    BusRecv::Event(event) => drop(there.publish(carried(&event))),
                    BusRecv::Lagged(_) => {}
                    BusRecv::Closed => return,
                },
                told = theirs.leaves() => match told {
                    BusRecv::Event(event) => drop(here.publish(carried(&event))),
                    BusRecv::Lagged(_) => {}
                    BusRecv::Closed => return,
                },
            }
        }
    });
}

fn carried(event: &BusEvent) -> BusEvent {
    wire::read(&wire::write(event).unwrap()).unwrap()
}

fn words(event: BusRecv) -> String {
    match event {
        BusRecv::Event(BusEvent::Trace(row)) => row.summary.clone(),
        BusRecv::Event(BusEvent::Reply(_)) => "a reply".to_owned(),
        BusRecv::Event(BusEvent::Session(session)) => session.title.clone(),
        BusRecv::Event(BusEvent::Project(_)) => "a project".to_owned(),
        BusRecv::Event(BusEvent::SessionDeleted(_)) => "a deletion".to_owned(),
        other => format!("{other:?}"),
    }
}

async fn heard(bus: &mut ade_core::BusSubscription, count: usize) -> Vec<String> {
    let mut all = Vec::new();
    while all.len() < count {
        let event = tokio::time::timeout(PATIENCE, bus.recv()).await.unwrap();
        all.push(words(event));
    }
    tokio::time::sleep(SOON).await;
    while let Some(event) = bus.try_recv() {
        all.push(words(event));
    }
    all
}

#[tokio::test]
async fn an_event_crosses_once_and_never_comes_back() {
    let (host, one, two) = (EventBus::new(64), EventBus::new(64), EventBus::new(64));
    let mut everywhere = [host.subscribe(), one.subscribe(), two.subscribe()];
    joined(&host, &one);
    joined(&host, &two);
    host.publish_trace(line("from the host"));
    one.publish_trace(line("from a window"));
    one.publish_reply(reply());
    two.publish_trace(line("from the other window"));
    for bus in &mut everywhere {
        let mut told = heard(bus, 4).await;
        told.sort_unstable();
        assert_eq!(
            told,
            [
                "a reply",
                "from a window",
                "from the host",
                "from the other window"
            ]
        );
    }
}

async fn drains(crossing: &mut Crossing) -> Vec<String> {
    let mut all = Vec::new();
    while let Ok(event) = tokio::time::timeout(SOON, crossing.leaves()).await {
        if matches!(event, BusRecv::Closed) {
            break;
        }
        all.push(words(event));
    }
    all
}

fn state(title: &str) -> BusEvent {
    BusEvent::Session(Arc::new(TaskSession::new(title, "", "/work")))
}

#[tokio::test]
async fn a_window_that_fell_behind_is_told_once_and_after_everything_older() {
    let bus = EventBus::new(64);
    let mut crossing = bus.crossing(Way::ToAWindow);
    for number in 0..10_000 {
        bus.publish(state(&number.to_string()));
        if number == 9_000 {
            bus.publish_reply(reply());
            bus.publish_project(Project::new("harbor", "/work"));
            bus.publish(BusEvent::SessionDeleted(SessionId::new()));
        }
    }
    let told = drains(&mut crossing).await;
    let (last, before) = told.split_last().unwrap();
    assert_eq!(
        last, "Lagged(1808)",
        "whoever reads the store now reads the newest"
    );
    let kept: Vec<String> = (0..8_192).map(|number| number.to_string()).collect();
    assert_eq!(before[..8_192], kept, "in their order");
    assert_eq!(
        before[8_192..],
        ["a reply", "a project", "a deletion"],
        "what no reading of the store brings back"
    );
    bus.publish(state("later"));
    assert_eq!(drains(&mut crossing).await, ["later"]);
}

#[tokio::test]
async fn a_window_that_reads_as_slowly_as_the_host_writes_still_gets_on() {
    let bus = EventBus::new(64);
    let mut crossing = bus.crossing(Way::ToAWindow);
    for number in 0..8_192 {
        bus.publish(state(&number.to_string()));
    }
    let (mut lags, mut events) = (0, 0);
    bus.publish_reply(reply());
    for number in 0..20_000 {
        bus.publish(state(&number.to_string()));
        match crossing.leaves().await {
            BusRecv::Lagged(_) => lags += 1,
            _ => events += 1,
        }
    }
    assert!(
        events > 19_000 && (1..=3).contains(&lags),
        "{events} {lags}"
    );
}

#[tokio::test]
async fn nothing_a_window_says_is_left_out_on_its_way_to_the_host() {
    let bus = EventBus::new(64);
    let mut crossing = bus.crossing(Way::ToTheHost);
    for number in 0..10_000 {
        bus.publish(state(&number.to_string()));
    }
    let told = drains(&mut crossing).await;
    let all: Vec<String> = (0..10_000).map(|number| number.to_string()).collect();
    assert_eq!(told, all);
}

#[tokio::test]
async fn a_crossing_keeps_no_bus_alive() {
    let bus = EventBus::new(64);
    let mut record = bus.record();
    let mut crossing = bus.crossing(Way::ToAWindow);
    let arrives = crossing.arrives();
    bus.publish_trace(line("the last"));
    drop(bus);
    assert_eq!(drains(&mut crossing).await[0], "the last");
    assert!(matches!(crossing.leaves().await, BusRecv::Closed));
    assert!(!arrives.publish(state("nobody hears")));
    assert!(record.recv().await.is_some());
    let ended = tokio::time::timeout(PATIENCE, record.recv()).await;
    assert!(ended.unwrap().is_none(), "the recorder may finish");
}

#[tokio::test]
async fn nothing_waits_for_a_crossing_that_is_gone() {
    let bus = EventBus::new(64);
    let crossing = bus.crossing(Way::ToAWindow);
    let arrives = crossing.arrives();
    drop(crossing);
    let mut heard = bus.subscribe();
    assert!(arrives.publish(BusEvent::SessionDeleted(SessionId::new())));
    assert!(matches!(heard.try_recv(), Some(BusRecv::Event(_))));
    assert_eq!(bus.publish_trace(line("x")), 1, "only the subscriber hears");
}
