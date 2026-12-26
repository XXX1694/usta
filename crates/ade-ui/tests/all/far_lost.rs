use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, EventBus, TraceKind, TracePayload, WindowId};
use ade_host::wire::{Challenge, PROTOCOL, Refusal, ToHost, ToWindow, Welcome};
use ade_host::{BUILD, Frame, Link, Place};
use ade_ui::{ids, toasts};
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;
use tokio::io::AsyncWriteExt as _;
use tokio::net::{UnixListener, UnixStream};
use tokio::runtime::Runtime;

use crate::support::wakeups::let_cards_rest;
use crate::support::{cockpit, feed, frame, open, open_session, trace, wait_until, world};

async fn says(stream: &mut UnixStream, said: ToWindow) {
    let frame = said.frame().unwrap().bytes().unwrap();
    stream.write_all(&frame).await.unwrap();
}

async fn takes_no_answer(door: UnixListener) {
    let (mut stream, _) = door.accept().await.unwrap();
    let welcome = Welcome {
        protocol: PROTOCOL,
        build: BUILD.to_owned(),
        pid: std::process::id(),
        terminals: Vec::new(),
        heard: 0,
        refused: Vec::new(),
        ledger: Default::default(),
        leaves_somebody: false,
        guests: 0,
    };
    let challenge = Challenge {
        number: "7f".to_owned(),
    };
    says(&mut stream, ToWindow::Challenge(challenge)).await;
    while let Ok(Some(frame)) = Frame::read(&mut stream).await {
        match ToHost::read(&frame).unwrap() {
            Some(ToHost::Hello(_)) => says(&mut stream, ToWindow::Welcome(welcome.clone())).await,
            Some(ToHost::Publish(number, _)) => {
                let refusal = Refusal {
                    terminal: None,
                    event: Some(number),
                    why: "this card was not shown here".to_owned(),
                };
                says(&mut stream, ToWindow::Refused(refusal)).await;
            }
            _ => {}
        }
    }
}

#[gpui_kit::test]
fn an_answer_the_host_does_not_take_brings_the_card_back(cx: &mut TestAppContext) {
    let runtime = Runtime::new().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let place = Place::of(folder.path());
    std::fs::create_dir_all(&place.folder).unwrap();
    let bus = EventBus::new(64);
    let door = {
        let _inside = runtime.enter();
        UnixListener::bind(&place.socket).unwrap()
    };
    runtime.spawn(takes_no_answer(door));
    let nowhere = "/nowhere/usta-host".into();
    let link = Link::begins(
        runtime.handle(),
        place,
        nowhere,
        WindowId::new(),
        Some(&bus),
    );

    let (shell, cx) = open(cx, Some(bus));
    cx.executor().allow_parking();
    cockpit(&shell, cx).update(cx, |it, cx| it.write_at_the_host(Arc::new(link), cx));
    let (_, running, _, mut events) = world();
    let request = TracePayload::Permission {
        request_id: "r1".to_owned(),
        tool: "Bash".to_owned(),
        detail: "make ship".to_owned(),
        asked: None,
        decision: None,
        settled: None,
    };
    let request = trace(&running, TraceKind::Permission, "Bash").with_payload(request);
    let card = request.id;
    events.push(BusEvent::Trace(Arc::new(request)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let_cards_rest(cx);

    cx.update(|window, cx| window.click(ids::permission_action(card, "allow"), cx));
    let is_sent = |cx: &mut gpui_kit::VisualTestContext| {
        shell.read_with(cx, |shell, cx| shell.session().read(cx).has_replied(card))
    };
    assert!(is_sent(cx));
    wait_until(cx, "the card to come back", |cx| !is_sent(cx));
    cx.executor().advance_clock(Duration::from_secs(1));
    frame(cx);
    cx.update(|window, cx| {
        let allow = window.find(ids::permission_action(card, "allow"));
        assert_ne!(allow.disabled(), Some(true), "it can be answered again");
        let told = toasts::shown(cx);
        assert_eq!(
            told[0].message().as_ref(),
            "It still waits. Answer the card again."
        );
    });
}

#[gpui_kit::test]
fn a_host_that_stays_away_is_told_once(cx: &mut TestAppContext) {
    let runtime = Runtime::new().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let place = Place::of(folder.path());
    let bus = EventBus::new(64);
    let nowhere = "/nowhere/usta-host".into();
    let link = Link::begins(
        runtime.handle(),
        place,
        nowhere,
        WindowId::new(),
        Some(&bus),
    );
    let trouble = link.trouble();
    let (shell, cx) = open(cx, Some(bus));
    cx.executor().allow_parking();
    cockpit(&shell, cx).update(cx, |it, cx| it.write_at_the_host(Arc::new(link), cx));
    wait_until(cx, "the host to be missed", |_| trouble.borrow().is_some());
    let told = |cx: &mut gpui_kit::VisualTestContext| {
        cx.update(|_, cx| {
            let all = toasts::shown(cx).into_iter();
            all.filter_map(|toast| toast.heading().map(ToString::to_string))
                .filter(|title| title == "Usta cannot reach its agents")
                .count()
        })
    };
    assert_eq!(told(cx), 0, "it may come back in a moment");
    wait_until(cx, "the absence to be told", |cx| {
        cx.executor().advance_clock(Duration::from_secs(1));
        told(cx) > 0
    });
    cx.executor().advance_clock(Duration::from_secs(3));
    assert_eq!(told(cx), 1);
}
