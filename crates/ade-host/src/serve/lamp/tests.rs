use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Instant;

use ade_core::{
    Asked, AskedKind, BusEvent, EventBus, PermissionDecision, SessionId, Stage, TaskSession,
    TraceEvent, TraceKind, TracePayload, UserReply, wire,
};
use tokio::io::{AsyncWriteExt as _, DuplexStream, duplex};

use super::*;
use crate::clerk::Clerk;
use crate::lamp::Waits;
use crate::windows::Windows;

type PutsOut<'a> = Box<dyn Fn(bool) + 'a>;

const PATIENCE: Duration = Duration::from_secs(60);
const LAMP: &str =
    "#!/bin/sh\necho lit >> '@ROOT@/lit'\ncat > /dev/null\necho out >> '@ROOT@/out'\n";

fn a_host(bus: &EventBus) -> Arc<Host> {
    Arc::new(Host {
        seats: Arc::default(),
        clerk: Clerk::sits_down(bus.clone(), None, None),
        tools: Arc::default(),
        known: Arc::new(Windows::on(bus.clone())),
        windows: watch::Sender::new(0),
        wants_to_stop: watch::Sender::new(None),
        everyone: watch::Sender::new(None),
        fell: None,
        guests: None,
    })
}

fn a_lamp(root: &Path) -> Lamp {
    let program = root.join("lamp");
    let script = LAMP.replace("@ROOT@", &root.display().to_string());
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    Lamp {
        program,
        args: Vec::new(),
        again_after: Duration::from_millis(20),
    }
}

fn lines_of(root: &Path, name: &str) -> usize {
    let written = fs::read_to_string(root.join(name)).unwrap_or_default();
    written.lines().count()
}

async fn until(what: &str, mut is_so: impl FnMut() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "{what} did not come");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sign_put_out_three_times_leaves_no_bridge_in_the_host() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let bus = EventBus::default();
    let host = a_host(&bus);
    let somebody_works = Roll {
        works: 1,
        ..Roll::default()
    };
    let (roll, rolls) = watch::channel(somebody_works.clone());
    let wanted = watch::Sender::new(true);
    let lit = keeps(Arc::clone(&host), a_lamp(&root), rolls, wanted.subscribe());
    let puts_out: [(&str, PutsOut<'_>); 3] = [
        (
            "a window comes",
            Box::new(|is_out| {
                host.windows.send_replace(usize::from(is_out));
            }),
        ),
        (
            "the switch goes off",
            Box::new(|is_out| {
                wanted.send_replace(!is_out);
            }),
        ),
        (
            "nobody is left",
            Box::new(|is_out| {
                roll.send_replace(match is_out {
                    true => Roll::default(),
                    false => somebody_works.clone(),
                });
            }),
        ),
    ];
    for (turn, (why, puts_out)) in puts_out.iter().enumerate() {
        let times = turn + 1;
        until("the sign", || lines_of(&root, "lit") == times).await;
        until("the bridge of the sign", || host.known.bridges() == 1).await;
        puts_out(true);
        until("the end of the sign", || lines_of(&root, "out") == times).await;
        assert_eq!(host.known.bridges(), 0, "a bridge is left after {why}");
        assert_eq!(host.known.remembered(), 0, "after {why}");
        puts_out(false);
    }
    drop(lit);
}

fn asks(number: &str, command: &str) -> TraceEvent {
    let payload = TracePayload::Permission {
        request_id: number.to_owned(),
        tool: "Bash".to_owned(),
        detail: command.to_owned(),
        asked: Some(Asked::new(AskedKind::Command, command)),
        decision: None,
        settled: None,
    };
    let kind = TraceKind::Permission;
    TraceEvent::new(SessionId::new(), Stage::Direct, "claude", kind, "").with_payload(payload)
}

fn names(cards: &[&TraceEvent]) -> Roll {
    let waits = cards.iter().map(|card| {
        let mut session = TaskSession::new("Totals", "", "/work/shop");
        session.id = card.session_id;
        Waits {
            session: Arc::new(session),
            card: Some(Arc::new(TraceEvent::clone(card))),
        }
    });
    Roll {
        waits: waits.collect(),
        ..Roll::default()
    }
}

fn allows(card: &TraceEvent, number: u64) -> Vec<u8> {
    let (request, _) = crate::cards::number_of(card).unwrap();
    let reply = UserReply::Permission {
        session_id: card.session_id,
        request_id: request.to_owned(),
        decision: PermissionDecision::AllowOnce,
        reason: None,
    };
    let written = wire::write(&BusEvent::Reply(Arc::new(reply))).unwrap();
    let said = ToHost::Publish(number, written);
    said.frame().unwrap().bytes().unwrap()
}

async fn answered(from: &mut DuplexStream) -> ToWindow {
    loop {
        let frame = Frame::read(&mut *from).await.unwrap().unwrap();
        match ToWindow::read(&frame).unwrap() {
            Some(ToWindow::Roll(_)) | None => {}
            Some(said) => return said,
        }
    }
}

async fn is_refused(from: &mut DuplexStream, number: u64) {
    let ToWindow::Refused(refusal) = answered(from).await else {
        panic!("a card the menu does not name was answered");
    };
    let told = (refusal.event, refusal.why.as_str());
    assert_eq!(told, (Some(number), "the menu does not name this card"));
}

#[tokio::test]
async fn an_answer_is_weighed_by_the_roll_of_its_moment_not_by_the_one_the_sign_was_lit_with() {
    let _listens = tracing::subscriber::set_default(tracing_subscriber::registry());
    let bus = EventBus::default();
    let host = a_host(&bus);
    let mut replies = bus.queue(|event| matches!(event, BusEvent::Reply(_)));
    let (stays, leaves) = (asks("r1", "make harbour"), asks("r2", "make quay"));
    for card in [&stays, &leaves] {
        bus.publish(BusEvent::Trace(Arc::new(card.clone())));
    }
    let (roll, rolls) = watch::channel(names(&[&stays, &leaves]));
    let (mut to, reads) = duplex(64 * 1024);
    let (writes, mut from) = duplex(64 * 1024);
    let there = Arc::clone(&host);
    let serving = tokio::spawn(async move { serves(&there, reads, writes, rolls).await });
    let nobody_asked = asks("r9", "make pier");
    to.write_all(&allows(&nobody_asked, 1)).await.unwrap();
    is_refused(&mut from, 1).await;

    roll.send_replace(names(&[&stays]));
    to.write_all(&allows(&leaves, 2)).await.unwrap();
    is_refused(&mut from, 2).await;

    roll.send_replace(names(&[&stays, &leaves]));
    to.write_all(&allows(&leaves, 3)).await.unwrap();
    assert_eq!(answered(&mut from).await, ToWindow::Heard(3));
    host.clerk.finishes().await;
    let Some(BusEvent::Reply(came)) = replies.recv().await else {
        unreachable!("only answers were waited for");
    };
    assert_eq!(came.request_id(), Some("r2"), "the one answer of its menu");
    serving.abort();
}
