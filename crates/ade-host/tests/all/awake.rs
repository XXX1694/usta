#![cfg(target_os = "macos")]

use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{AgentStatus, BusEvent, TaskSession, wire};
use ade_host::holder;
use ade_host::wire::ToHost;

use crate::window::{PATIENCE, Room, Window};

pub fn keeps_the_mac_awake(host: u32) -> bool {
    let told = Command::new("/usr/bin/pmset")
        .args(["-g", "assertions"])
        .output()
        .unwrap();
    let own = format!("pid {host}(");
    let told = String::from_utf8_lossy(&told.stdout).into_owned();
    let mut lines = told.lines();
    lines.any(|line| line.contains(&own) && line.contains("PreventUserIdleSystemSleep"))
}

async fn until(what: &str, is_so: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "{what}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_with_an_agent_at_work_keeps_the_mac_awake_and_a_killed_one_does_not() {
    let room = Room::keeping();
    let mut window = Window::opens(&room).await;
    let host = holder(&room.place).unwrap().unwrap();
    assert!(!keeps_the_mac_awake(host));

    let mut session = TaskSession::new("shop", "", "/work/shop");
    session.agent_status = AgentStatus::Working;
    let written = wire::write(&BusEvent::Session(Arc::new(session))).unwrap();
    window.says(ToHost::Publish(1, written)).await;
    until("the Mac to be kept awake", || keeps_the_mac_awake(host)).await;

    unsafe { libc::kill(i32::try_from(host).unwrap(), libc::SIGKILL) };
    until("macOS to forget it", || !keeps_the_mac_awake(host)).await;
}
