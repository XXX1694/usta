#![cfg(unix)]

use std::io::ErrorKind;
use std::os::unix::net::UnixListener;
use std::process::Command;

use ade_bridge::{Doorstep, Forwarder};
use ade_core::HELD_BY;
use serde_json::Value;

use crate::sockets::{said_by, script_that_finds, socket_in};
use crate::support::{bash, hook};

struct Left {
    _home: tempfile::TempDir,
    forwarder: Forwarder,
    owner: String,
}

impl Left {
    fn at(doorstep: &str) -> Self {
        let mut gone = Command::new("/usr/bin/true").spawn().unwrap();
        let owner = gone.id();
        gone.wait().unwrap();
        Self::by(owner, doorstep, tempfile::tempdir().unwrap())
    }

    fn by(owner: u32, doorstep: &str, home: tempfile::TempDir) -> Self {
        let owner = owner.to_string();
        let forwarder = script_that_finds(home.path(), Doorstep::Port(4242));
        std::fs::write(&forwarder.endpoint, format!("{doorstep}\n{owner}\n")).unwrap();
        Self {
            _home: home,
            forwarder,
            owner,
        }
    }

    fn by_a_host() -> Self {
        Self::at("/nowhere/bridge.sock")
    }

    async fn says_to(&self, known: &[(&str, &str)], event: &str) -> String {
        let mut command = Command::new(&self.forwarder.script);
        command.args(["guard", event]);
        command.env_remove(SESSION.0).env_remove(HELD_BY);
        command.envs(known.iter().copied());
        let body = hook(event, bash("toolu_1", "rm -r build"));
        said_by(command, body).await.unwrap()
    }

    fn was_waited_for(&self) -> bool {
        self.forwarder
            .endpoint
            .with_extension("gone-guard")
            .exists()
    }
}

const SESSION: (&str, &str) = ("USTA_SESSION", "0194b3f0-0000-7000-8000-000000000001");

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_fell_and_its_agent_no_call_runs_unchecked() {
    let left = Left::by_a_host();
    let its_agent = [SESSION, (HELD_BY, left.owner.as_str())];
    for _ in 0..2 {
        let said = left.says_to(&its_agent, "PreToolUse").await;
        let said: Value = serde_json::from_str(&said).unwrap();
        let said = &said["hookSpecificOutput"];
        assert_eq!(said["permissionDecision"], "deny");
        let why = said["permissionDecisionReason"].as_str().unwrap();
        assert!(why.contains("does not answer"), "{why}");
        assert!(why.contains("open Usta"), "{why}");
    }
    assert_eq!(left.says_to(&its_agent, "SessionStart").await, "");
    std::fs::remove_file(&left.forwarder.endpoint).unwrap();
    let said = left.says_to(&its_agent, "PreToolUse").await;
    assert_eq!(
        said, "",
        "a host that left in order takes its address along"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_fell_and_a_claude_of_the_person_passes_at_once() {
    let left = Left::by_a_host();
    for _ in 0..2 {
        assert_eq!(left.says_to(&[], "PreToolUse").await, "");
        assert!(!left.was_waited_for(), "the hook looked for Usta");
    }
    let held_alone = [(HELD_BY, left.owner.as_str())];
    assert_eq!(left.says_to(&held_alone, "PreToolUse").await, "");
    assert!(!left.was_waited_for(), "the hook looked for Usta");
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_host_that_holds_an_agent_can_leave_it_without_checks() {
    let left = Left::by_a_host();
    assert_eq!(left.says_to(&[SESSION], "PreToolUse").await, "");
    let anothers = [SESSION, (HELD_BY, "1")];
    assert_eq!(left.says_to(&anothers, "PreToolUse").await, "");
    let window = Left::at("4242");
    let its_agent = [SESSION, (HELD_BY, window.owner.as_str())];
    assert_eq!(window.says_to(&its_agent, "PreToolUse").await, "");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_froze_before_it_fell_leaves_no_way_past_the_checks() {
    let left = Left::by_a_host();
    let now = ade_core::time::now().timestamp().to_string();
    std::fs::write(left.forwarder.endpoint.with_extension("stalled"), now).unwrap();
    let its_agent = [SESSION, (HELD_BY, left.owner.as_str())];
    let said = left.says_to(&its_agent, "PreToolUse").await;
    assert!(said.contains("\"deny\""), "{said}");
    assert_eq!(left.says_to(&[SESSION], "PreToolUse").await, "");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_froze_never_lets_its_agent_go_unchecked() {
    let home = tempfile::tempdir().unwrap();
    let socket = home.path().join("door");
    let _frozen = UnixListener::bind(&socket).unwrap();
    let left = Left::by(std::process::id(), socket.to_str().unwrap(), home);
    let its_agent = [SESSION, (HELD_BY, left.owner.as_str())];
    let (stalled, unheard) = (left.forwarder.stalled(), left.forwarder.unheard());
    let now = ade_core::time::now().timestamp();
    std::fs::write(&stalled, format!("{now}\n")).unwrap();
    let said = left.says_to(&its_agent, "PreToolUse").await;
    assert!(said.contains("\"deny\""), "a mark lets nobody by: {said}");
    assert!(said.contains("stopped answering"), "{said}");
    std::fs::remove_file(&stalled).unwrap();
    for _ in 0..2 {
        std::fs::write(&unheard, format!("{} 59\n", now - 5)).unwrap();
        let said = left.says_to(&its_agent, "PreToolUse").await;
        assert!(said.contains("\"deny\""), "a minute has passed: {said}");
        assert!(said.contains("open Usta"), "{said}");
        assert!(!stalled.exists(), "the guards do not rest");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn another_program_with_the_number_of_the_host_is_not_a_silent_host() {
    let home = tempfile::tempdir().unwrap();
    let socket = home.path().join("door");
    drop(UnixListener::bind(&socket).unwrap());
    let left = Left::by(std::process::id(), socket.to_str().unwrap(), home);
    let its_agent = [SESSION, (HELD_BY, left.owner.as_str())];
    for _ in 0..2 {
        let said = left.says_to(&its_agent, "PreToolUse").await;
        assert!(said.contains("does not answer"), "{said}");
    }
    let silence = left.forwarder.endpoint.with_extension("unheard");
    assert!(!silence.exists(), "nothing that would let calls pass later");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hook_does_not_follow_a_folder_that_was_swapped_for_a_link() {
    let (home, others) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let stranger = UnixListener::bind(others.path().join("bridge.sock")).unwrap();
    stranger.set_nonblocking(true).unwrap();
    std::os::unix::fs::symlink(others.path(), home.path().join("host")).unwrap();
    let socket = socket_in(home.path());
    assert!(socket.exists(), "it can be reached through the link");
    let left = Left::by(std::process::id(), socket.to_str().unwrap(), home);
    let its_agent = [SESSION, (HELD_BY, left.owner.as_str())];
    let said = left.says_to(&its_agent, "PreToolUse").await;
    assert!(said.contains("\"deny\""), "{said}");
    let came = stranger.accept().unwrap_err();
    assert_eq!(came.kind(), ErrorKind::WouldBlock, "nobody asked it");
}
