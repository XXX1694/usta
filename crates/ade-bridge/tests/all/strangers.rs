use std::path::Path;
use std::time::Duration;

use ade_bridge::Forwarder;
use serde_json::Value;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use crate::doors::{a_bridge_and_its_script, allow, asks, edit, guards, leads};
use crate::support::{PATIENCE, answer_on, bash, macos_has_looked_at, rig, waiting_card};

async fn a_stranger_who_never_gives_up(port: u16) {
    loop {
        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)).await {
            let mut nothing = [0_u8; 1];
            let _ = stream.read(&mut nothing).await;
        }
    }
}

async fn guards_hold_against(strangers: usize) {
    ade_core::allow_many_files().unwrap();
    let (_home, bus, bridge, forwarder) = a_bridge_and_its_script().await;
    let session = leads();
    bus.publish_session(session.clone());
    let mut crowd = tokio::task::JoinSet::new();
    for _ in 0..strangers {
        crowd.spawn(a_stranger_who_never_gives_up(bridge.port()));
    }
    tokio::time::sleep(Duration::from_millis(700)).await;
    let mut broken_off = 0;
    for number in 0..10 {
        let said = guards(&forwarder, &session, edit("x")).await;
        assert!(said.contains("\"deny\""), "{number}: {said}");
        assert!(!forwarder.stalled().exists(), "{number}");
        broken_off += u32::from(said.contains("once more"));
    }
    println!("{broken_off} of 10 calls were refused because the way broke off");
    crowd.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn two_hundred_strangers_silence_no_guard() {
    guards_hold_against(200).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn four_hundred_strangers_silence_no_guard() {
    guards_hold_against(400).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn more_strangers_than_there_are_places_silence_no_guard() {
    guards_hold_against(1_500).await;
}

#[derive(Clone, Copy)]
enum Answers {
    Nothing,
    OnlyThatItLives,
    OnlyByHangingUp,
}

async fn heard(mut stream: TcpStream, answers: Answers) {
    let mut asked = [0_u8; 4];
    let is_a_look = stream.read(&mut asked).await.is_ok() && asked.starts_with(b"GET ");
    match answers {
        Answers::Nothing => {}
        Answers::OnlyThatItLives if is_a_look => {
            let lives = b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n";
            stream.write_all(lives).await.unwrap();
        }
        Answers::OnlyByHangingUp if is_a_look => {}
        _ => std::future::pending().await,
    }
}

async fn an_usta_that_answers(home: &Path, answers: Answers, owner: u32) -> Forwarder {
    let forwarder = Forwarder::at(home);
    forwarder.write_script().unwrap();
    macos_has_looked_at(&forwarder.script);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    forwarder.publish(port, "token").unwrap();
    std::fs::write(&forwarder.endpoint, format!("{port}\n{owner}\n")).unwrap();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(heard(stream, answers));
        }
    });
    forwarder
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_usta_did_not_finish_checking_is_refused_while_usta_lives() {
    for answers in [
        Answers::Nothing,
        Answers::OnlyThatItLives,
        Answers::OnlyByHangingUp,
    ] {
        let home = tempfile::tempdir().unwrap();
        let forwarder = an_usta_that_answers(home.path(), answers, std::process::id()).await;
        let said = guards(&forwarder, &leads(), edit("x")).await;
        let said: Value = serde_json::from_str(&said).unwrap();
        let decision = &said["hookSpecificOutput"];
        assert_eq!(decision["permissionDecision"], "deny");
        let reason = decision["permissionDecisionReason"].as_str().unwrap();
        assert!(reason.contains("once more"), "{reason}");
        assert!(!forwarder.stalled().exists(), "it lives");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_goes_on_when_usta_is_gone() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = an_usta_that_answers(home.path(), Answers::Nothing, 999_999).await;
    let said = guards(&forwarder, &leads(), edit("x")).await;
    assert_eq!(said, "", "nobody is there to forbid anything");
}

#[tokio::test(flavor = "multi_thread")]
async fn who_shows_no_key_is_put_out_and_who_has_one_may_wait() {
    let mut rig = rig().await;
    let waits = asks(&rig, "N-1", bash("toolu_1", "make")).await;
    let card = rig.until("the card", waiting_card).await;
    let port = rig.bridge.port();
    let mut stranger = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut nothing = [0_u8; 1];
    let closed = tokio::time::timeout(PATIENCE, stranger.read(&mut nothing)).await;
    assert!(matches!(closed.unwrap(), Ok(0) | Err(_)), "shown out");
    allow(&rig, &card);
    let answered = tokio::time::timeout(PATIENCE, answer_on(waits)).await;
    assert_eq!(answered.unwrap().0, 200);
}

async fn a_frozen_usta_whose_door_is_full(home: &Path) -> (Forwarder, Vec<TcpStream>) {
    let forwarder = Forwarder::at(home);
    forwarder.write_script().unwrap();
    macos_has_looked_at(&forwarder.script);
    let frozen = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = frozen.local_addr().unwrap().port();
    forwarder.publish(port, "token").unwrap();
    std::mem::forget(frozen);
    let (mut waiting, mut turned_away) = (Vec::new(), 0);
    while turned_away < 3 {
        let comes = TcpStream::connect(("127.0.0.1", port));
        match tokio::time::timeout(Duration::from_millis(500), comes).await {
            Ok(stream) => waiting.push(stream.unwrap()),
            Err(_) => turned_away += 1,
        }
    }
    (forwarder, waiting)
}

fn seconds_ago(age: u64) -> String {
    let now = std::time::SystemTime::now();
    let since = now.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    format!("{}\n", since - age)
}

#[tokio::test(flavor = "multi_thread")]
async fn an_usta_nobody_reaches_for_a_minute_holds_the_agents_no_longer() {
    let home = tempfile::tempdir().unwrap();
    let (forwarder, _waiting) = a_frozen_usta_whose_door_is_full(home.path()).await;
    for (since, is_refused) in [(None, true), (Some(5), true), (Some(70), false)] {
        if let Some(age) = since {
            std::fs::write(forwarder.unheard(), seconds_ago(age)).unwrap();
        }
        let said = guards(&forwarder, &leads(), edit("x")).await;
        assert_eq!(said.contains("once more"), is_refused, "{since:?}: {said}");
        assert_eq!(forwarder.stalled().exists(), !is_refused, "{since:?}");
        assert!(forwarder.unheard().exists());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_door_that_is_shut_while_usta_lives_lets_nothing_pass() {
    let (_home, bus, bridge, forwarder) = a_bridge_and_its_script().await;
    let session = leads();
    bus.publish_session(session.clone());
    let ours = std::fs::read_to_string(&forwarder.endpoint).unwrap();
    let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let shut = nobody.local_addr().unwrap().port();
    drop(nobody);
    let theirs = ours.replace(&bridge.port().to_string(), &shut.to_string());
    std::fs::write(&forwarder.endpoint, theirs).unwrap();
    let said = guards(&forwarder, &session, edit("x")).await;
    assert!(said.contains("once more"), "{said}");
    std::fs::write(&forwarder.endpoint, ours).unwrap();
    let said = guards(&forwarder, &session, edit("x")).await;
    assert!(said.contains("\"deny\"") && !said.contains("once more"));
    assert!(!forwarder.unheard().exists(), "somebody was heard");
}
