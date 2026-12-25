use std::process::Command;
use std::time::{Duration, Instant};

use ade_core::EventBus;
use ade_host::wire::{Leaves, ToHost, ToWindow, When};
use ade_host::{Place, Stopped, claim, claim_or_find, holder, run, stop};
use tokio::net::UnixStream;

use crate::window::{PATIENCE, Room, Window, program};

pub fn lives(process: &str) -> bool {
    let told = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", process])
        .output()
        .unwrap();
    let told = String::from_utf8(told.stdout).unwrap();
    !told.trim().is_empty() && !told.trim().starts_with('Z')
}

pub async fn process_in(window: &mut Window, script: &str) -> String {
    let mut screen = window.runs(&format!("echo \"pid $$ .\"; {script}")).await;
    window.until(&mut screen, " .").await;
    let text = screen.text();
    text.split_whitespace().nth(1).unwrap().to_owned()
}

#[tokio::test]
async fn stopping_ends_every_program_also_the_one_that_does_not_want_to() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let quiet = process_in(&mut window, "sleep 600").await;
    let stubborn = process_in(&mut window, "trap '' HUP TERM; while :; do sleep 1; done").await;
    assert!(lives(&quiet) && lives(&stubborn));
    let told = Command::new(program())
        .args(["stop", "--data"])
        .arg(room.folder.path())
        .output()
        .unwrap();
    assert!(told.status.success(), "{told:?}");
    assert_eq!(told.stdout, b"Stopped 2 terminals.\n");
    assert!(!lives(&quiet) && !lives(&stubborn));
    assert_eq!(holder(&room.place).unwrap(), None);
    loop {
        if let ToWindow::Leaving(why, count) = window.hears().await {
            assert_eq!((why, count), (Leaves::Stopped, 2));
            break;
        }
    }
    let again = stop(&room.place).await.unwrap();
    assert_eq!(again, Stopped::NobodyWasThere);
}

#[tokio::test]
async fn a_host_told_to_stop_when_idle_waits_for_the_last_program() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let mut screen = window.runs("read x; echo bye").await;
    window.says(ToHost::Stop(When::WhenIdle)).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(holder(&room.place).unwrap().is_some());
    let terminal = screen.shown.terminal;
    window.says(ToHost::Input(terminal, b"\r".to_vec())).await;
    assert_eq!(window.end_of(&mut screen).await.code, Some(0));
    assert!(matches!(
        window.hears().await,
        ToWindow::Leaving(Leaves::Stopped, 0)
    ));
}

#[tokio::test]
async fn a_host_that_does_not_answer_is_ended_and_its_programs_with_it() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let program = process_in(&mut window, "sleep 600").await;
    let host = i32::try_from(window.welcome.pid).unwrap();
    unsafe { libc::kill(host, libc::SIGSTOP) };
    let stopped = stop(&room.place).await.unwrap();
    assert_eq!(stopped, Stopped::ByForce);
    let begun = Instant::now();
    while lives(&program) {
        assert!(begun.elapsed() < PATIENCE);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn a_host_nobody_needs_leaves_by_itself() {
    let folder = tempfile::tempdir().unwrap();
    let place = Place::of(folder.path());
    let lock = claim(&place).unwrap();
    assert!(claim(&place).unwrap().is_none(), "one at a time");
    let (own, idle) = (place.clone(), Duration::from_millis(300));
    let bus = EventBus::default();
    let running = tokio::spawn(async move { run(&own, lock, bus, idle, || {}).await });
    while !place.socket.exists() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let mut window = Window::greets(UnixStream::connect(&place.socket).await.unwrap()).await;
    let mut screen = window.runs("sleep 1; echo done").await;
    window.until(&mut screen, "done").await;
    window.end_of(&mut screen).await;
    assert!(!running.is_finished(), "a window looks");
    drop(window);
    let ended = tokio::time::timeout(PATIENCE, running).await;
    ended.unwrap().unwrap().unwrap();
    assert!(!place.socket.exists());
    let next = claim_or_find(&place).unwrap();
    assert!(next.is_some(), "its place is free");
}
