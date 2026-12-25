use std::time::Duration;

use ade_core::{
    BusEvent, BusRecv, Crossing, EventBus, SessionId, Stage, TraceEvent, TraceKind, UserReply, wire,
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
    let (mut ours, mut theirs) = (first.crossing(), second.crossing());
    let (here, there) = (ours.arrives(), theirs.arrives());
    tokio::spawn(async move {
        loop {
            tokio::select! {
                told = ours.leaves() => match told {
                    BusRecv::Event(event) => there.publish(carried(&event)),
                    BusRecv::Lagged(_) => {}
                    BusRecv::Closed => return,
                },
                told = theirs.leaves() => match told {
                    BusRecv::Event(event) => here.publish(carried(&event)),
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
        all.push(words(event));
    }
    all
}

#[tokio::test]
async fn who_does_not_listen_is_told_how_much_was_left_out_and_every_reply_arrives() {
    let bus = EventBus::new(64);
    let mut crossing = bus.crossing();
    for number in 0..10_000 {
        bus.publish_trace(line(&number.to_string()));
        if number % 5_000 == 4_999 {
            bus.publish_reply(reply());
        }
    }
    let told = drains(&mut crossing).await;
    assert_eq!(told[0], "Lagged(1809)");
    assert_eq!(told.iter().filter(|said| *said == "a reply").count(), 2);
    let lines: Vec<usize> = told.iter().filter_map(|said| said.parse().ok()).collect();
    assert_eq!(lines, (0..8_191).collect::<Vec<_>>(), "in their order");

    bus.publish_trace(line("later"));
    assert_eq!(drains(&mut crossing).await, ["later"]);
}

#[tokio::test]
async fn nothing_waits_for_a_crossing_that_is_gone() {
    let bus = EventBus::new(64);
    let crossing = bus.crossing();
    let arrives = crossing.arrives();
    drop(crossing);
    let mut heard = bus.subscribe();
    arrives.publish(BusEvent::SessionDeleted(SessionId::new()));
    assert!(matches!(heard.try_recv(), Some(BusRecv::Event(_))));
    assert_eq!(bus.publish_trace(line("x")), 1, "only the subscriber hears");
}
