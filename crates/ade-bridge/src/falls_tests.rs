use std::time::Duration;

use ade_core::{
    BusEvent, EventBus, PermissionDecision, SessionId, TaskSession, TraceEvent, TracePayload,
    UserReply,
};
use serde_json::{Value, json};

use tokio::sync::mpsc::unbounded_channel;

use crate::doorstep::{Bound, Doorstep};
use crate::guards::Guards;
use crate::key::Key;
use crate::server::{Door, Incoming, Shared};
use crate::support::{Answered, PATIENCE, Rig, bash, hook, post, rig, waiting_card};

const AT_ONCE: Duration = Duration::from_secs(1);

async fn orchestrating() -> Rig {
    let mut rig = rig().await;
    let session = TaskSession::new("Leads", "", "/Users/dev/work/harbor").orchestrating(true);
    rig.bus.publish_session(session.clone());
    rig.session = session;
    rig
}

fn falls(rig: &Rig) {
    rig.bridge.engine.send(Incoming::Fall(None)).unwrap();
}

fn its_room_falls(rig: &Rig) {
    let session = Some(rig.session.id);
    rig.bridge.engine.send(Incoming::Fall(session)).unwrap();
}

async fn is_denied(rig: &Rig, call: Value) -> bool {
    let body = hook("PreToolUse", call);
    let asked = rig.send("/ask/PreToolUse", &body);
    let (status, said) = tokio::time::timeout(AT_ONCE, asked).await.unwrap();
    assert!(status == 200 || status == 204, "{status}");
    said.contains("\"deny\"")
}

fn edit() -> Value {
    json!({ "tool_name": "Edit", "tool_input": { "file_path": "/work/src/lib.rs" } })
}

async fn the_bans_hold(rig: &Rig) {
    assert!(is_denied(rig, edit()).await);
    assert!(is_denied(rig, bash("toolu_open", "open -a Simulator")).await);
    assert!(!is_denied(rig, bash("toolu_list", "ls")).await);
}

fn allow(rig: &Rig, card: &TraceEvent) {
    let TracePayload::Permission { request_id, .. } = &card.payload else {
        panic!("not a permission card");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: card.session_id,
        request_id: request_id.clone(),
        decision: PermissionDecision::AllowOnce,
        reason: None,
    });
}

async fn is_allowed(answer: Answered) -> bool {
    let (status, said) = tokio::time::timeout(AT_ONCE, answer)
        .await
        .unwrap()
        .unwrap();
    status == 200 && said.contains("\"allow\"")
}

#[tokio::test(flavor = "multi_thread")]
async fn an_engine_that_fell_is_raised_and_the_next_hook_gets_its_answer() {
    let mut rig = orchestrating().await;
    the_bans_hold(&rig).await;
    let (before, kept) = rig.asks(bash("toolu_kept", "make")).await;

    falls(&rig);
    its_room_falls(&rig);
    the_bans_hold(&rig).await;

    let (after, card) = rig.asks(bash("toolu_next", "make test")).await;
    allow(&rig, &card);
    assert!(is_allowed(after).await);
    allow(&rig, &kept);
    assert!(is_allowed(before).await);
    the_bans_hold(&rig).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_bans_hold_and_nobody_waits_long_while_there_is_no_engine() {
    let rig = orchestrating().await;
    let mut falls = rig.bridge.falls();
    for _ in 0..5 {
        self::falls(&rig);
    }
    let is_down = falls.wait_for(|falls| falls.is_deaf());
    drop(
        tokio::time::timeout(AT_ONCE, is_down)
            .await
            .unwrap()
            .unwrap(),
    );
    for _ in 0..3 {
        the_bans_hold(&rig).await;
    }
    let stands = falls.wait_for(|falls| !falls.is_deaf());
    drop(
        tokio::time::timeout(AT_ONCE * 20, stands)
            .await
            .unwrap()
            .unwrap(),
    );
    the_bans_hold(&rig).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn many_falls_in_many_sessions_are_one_piece_of_news() {
    let mut rig = orchestrating().await;
    let news = rig.bridge.falls();
    assert_eq!(news.borrow().series(), 0);
    let mut sessions = vec![rig.session.clone()];
    for _ in 0..3 {
        let next = TaskSession::new("One more", "", "/Users/dev/work/harbor");
        rig.bus.publish_session(next.clone());
        sessions.push(next);
    }
    for session in sessions {
        rig.session = session;
        falls(&rig);
        its_room_falls(&rig);
    }
    let (after, card) = rig.asks(bash("toolu_next", "make")).await;
    allow(&rig, &card);
    assert!(is_allowed(after).await);
    assert_eq!(news.borrow().series(), 1);
    assert!(!news.borrow().is_deaf());
    assert_eq!(news.borrow().said(), "a test dropped the engine");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_that_was_on_its_way_when_the_engine_fell_is_asked_again() {
    let mut rig = orchestrating().await;
    falls(&rig);
    let (answer, card) = rig.asks(bash("toolu_1", "make")).await;
    its_room_falls(&rig);
    rig.quiet().await;
    allow(&rig, &card);
    assert!(is_allowed(answer).await);
    let cards = rig.rows().into_iter().filter(|row| row.id == card.id);
    assert_eq!(cards.count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_that_keeps_falling_leaves_the_others_their_ears() {
    let mut rig = rig().await;
    let quiet = rig.session.clone();
    let noisy = TaskSession::new("Noisy", "", "/Users/dev/work/other");
    rig.bus.publish_session(noisy.clone());
    rig.session = noisy;
    for _ in 0..8 {
        its_room_falls(&rig);
    }
    let mut falls = rig.bridge.falls();
    let is_missed = falls.wait_for(|falls| falls.misses_a_session());
    drop(
        tokio::time::timeout(AT_ONCE, is_missed)
            .await
            .unwrap()
            .unwrap(),
    );
    rig.quiet().await;
    let told = rig.rows();
    assert_eq!(told.len(), 1, "one row, however often: {told:?}");
    assert_eq!(told[0].session_id, rig.session.id);
    rig.session = quiet;
    let (answer, card) = rig.asks(bash("toolu_1", "make")).await;
    allow(&rig, &card);
    assert!(is_allowed(answer).await);
    assert!(!rig.bridge.falls().borrow().is_deaf());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_door_that_fell_opens_on_the_same_port_and_nobody_is_turned_away() {
    let (incoming, mut heard) = unbounded_channel();
    let guards = Guards::on(&EventBus::new(16));
    let key = Key::new().unwrap();
    let shared = Shared::new(
        key.clone(),
        incoming,
        guards,
        None,
        AT_ONCE,
        std::path::Path::new("/nowhere"),
    );
    let bound = Bound::to_a_port().unwrap();
    let Doorstep::Port(port) = bound.doorstep().unwrap() else {
        panic!("a port was asked for");
    };
    let door = Door::over(bound, shared);
    let session = SessionId::new().to_string();
    let first = tokio::spawn(door.serve());
    first.abort();
    assert!(first.await.unwrap_err().is_cancelled());

    let body = hook("Stop", json!({}));
    let knocks = tokio::spawn(async move {
        post(
            port,
            "/notify/Stop",
            Some(&key.now()),
            Some(&session),
            &body,
        )
        .await
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!knocks.is_finished());
    let _second = tokio::spawn(door.serve());
    let answered = tokio::time::timeout(AT_ONCE, knocks).await.unwrap();
    assert_eq!(answered.unwrap().0, 204);
    assert!(matches!(heard.recv().await, Some(Incoming::Event { .. })));
}

const DOOR: usize = 1;
const PROOFS: usize = 3;

async fn until(what: &str, is_so: impl Fn() -> bool) {
    let waited = tokio::time::timeout(PATIENCE, async {
        while !is_so() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    assert!(waited.await.is_ok(), "{what}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_door_of_a_bridge_is_watched_and_opens_again() {
    let mut rig = orchestrating().await;
    let falls = rig.bridge.falls();
    rig.bridge.parts[DOOR].falls().await;
    until("the fall to be seen", || falls.borrow().series() == 1).await;
    the_bans_hold(&rig).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_proofs_of_a_bridge_are_watched_and_know_the_task_they_were_at() {
    let mut rig = rig().await;
    let prompt = json!({ "prompt": "Add a price" });
    rig.told("UserPromptSubmit", prompt).await;
    let falls = rig.bridge.falls();
    rig.bridge.parts[PROOFS].falls().await;
    until("the fall to be seen", || falls.borrow().series() == 1).await;

    let edited = json!({
        "tool_name": "Edit",
        "tool_use_id": "toolu_1",
        "tool_input": { "file_path": "/work/price.rs", "old_string": "a", "new_string": "b" },
        "tool_response": { "filePath": "/work/price.rs", "structuredPatch": [{
            "oldStart": 1, "oldLines": 1, "newStart": 1, "newLines": 1, "lines": ["-a", "+b"],
        }] },
    });
    rig.told("PostToolUse", edited).await;
    rig.stops("Added.", &[]).await;
    let proof = rig
        .until("the proof", |event| match event {
            BusEvent::Proof(proof) => Some(proof.asked.clone()),
            _ => None,
        })
        .await;
    assert_eq!(proof, "Add a price");
}

async fn is_raised_after_it_hangs(rig: &mut Rig, session: Option<SessionId>) {
    rig.bridge.engine.send(Incoming::Hang(session)).unwrap();
    let request = rig.hold("PermissionRequest", bash("toolu_1", "make"));
    the_bans_hold(rig).await;
    let mut falls = rig.bridge.falls();
    let raised = falls.wait_for(|falls| falls.series() == 1);
    drop(tokio::time::timeout(PATIENCE * 4, raised).await.unwrap());
    let card = rig.until("the card", waiting_card).await;
    allow(rig, &card);
    assert!(is_allowed(request).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_engine_that_hangs_is_raised_and_the_waiting_question_answered() {
    let mut rig = orchestrating().await;
    is_raised_after_it_hangs(&mut rig, None).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_that_hangs_is_raised_and_the_waiting_question_answered() {
    let mut rig = orchestrating().await;
    let session = Some(rig.session.id);
    is_raised_after_it_hangs(&mut rig, session).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_allow_pressed_while_there_is_no_engine_is_not_lost_in_the_noise() {
    let mut rig = orchestrating().await;
    let (answer, card) = rig.asks(bash("toolu_1", "make")).await;
    let mut news = rig.bridge.falls();
    for _ in 0..4 {
        falls(&rig);
    }
    let is_down = news.wait_for(|falls| falls.is_deaf());
    drop(
        tokio::time::timeout(AT_ONCE, is_down)
            .await
            .unwrap()
            .unwrap(),
    );
    allow(&rig, &card);
    let noise = TaskSession::new("Noise", "", "/Users/dev/work/other");
    for number in 0..5_000 {
        let mut told = noise.clone();
        told.activity = Some(format!("line {number}"));
        rig.bus.publish_session(told);
    }
    let (status, said) = tokio::time::timeout(PATIENCE, answer)
        .await
        .unwrap()
        .unwrap();
    assert!(status == 200 && said.contains("\"allow\""), "{said}");
}
