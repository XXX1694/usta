use std::time::{Duration, Instant};

use ade_core::WindowId;
use ade_host::{Link, holder};
use ade_terminal::{GridSize, Rgb, Terminal, TerminalEvent};
use tokio::net::UnixStream;
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::timeout;

use crate::window::{PATIENCE, Room, Window, program, shell};

fn links(room: &Room, window: WindowId) -> Link {
    let program = program().to_owned();
    Link::begins(&Handle::current(), room.place.clone(), program, window)
}

async fn until(what: &str, mut is_so: impl FnMut() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "{what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn shows(terminal: &Terminal, words: &str) {
    until(words, || terminal.screen_text().contains(words)).await;
}

async fn end_of(events: &mut UnboundedReceiver<TerminalEvent>) -> Option<i32> {
    loop {
        let event = tokio::time::timeout(PATIENCE, events.recv()).await;
        if let Some(TerminalEvent::Exited(code)) = event.unwrap() {
            return code;
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_far_terminal_is_typed_into_resized_and_ends_like_an_own_one() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let script = "printf '\\033]0;named\\007'; while read word; do echo \"$word $(stty size)\"; [ $word = bye ] && exit 3; done";
    let (terminal, mut events) = link.opens(None, shell(script)).await.unwrap();
    terminal.send_text("first\r");
    shows(&terminal, "first 10 60").await;
    terminal.resize(GridSize::new(44, 12));
    terminal.send_text("second\r");
    shows(&terminal, "second 12 44").await;
    let mut titles = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let TerminalEvent::Title(title) = event {
            titles.push(title);
        }
    }
    assert!(titles.contains(&"named".to_owned()));
    terminal.send_text("bye\r");
    assert_eq!(end_of(&mut events).await, Some(3));
    drop(terminal);
    let begun = Instant::now();
    while !Window::opens(&room).await.welcome.terminals.is_empty() {
        assert!(begun.elapsed() < PATIENCE, "nobody wants it any more");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_a_far_terminal_ends_its_program_and_leaving_it_does_not() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let (left, _events) = link
        .opens(None, shell("echo stays; sleep 600"))
        .await
        .unwrap();
    let (closed, mut events) = link.opens(None, shell("sleep 600")).await.unwrap();
    shows(&left, "stays").await;
    drop(left);
    closed.ends();
    assert_eq!(end_of(&mut events).await, None, "a signal ended it");
    let other = Window::opens(&room).await;
    let living = other.welcome.terminals.iter();
    assert_eq!(living.filter(|seen| seen.ended.is_none()).count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_broken_connection_is_made_again_and_the_screen_is_whole() {
    let room = Room::new();
    let id = WindowId::new();
    let link = links(&room, id);
    let script =
        "i=0; while [ $i -lt 100 ]; do i=$((i+1)); echo \"line $i\"; sleep 0.01; done; read x";
    let (terminal, _events) = link.opens(None, shell(script)).await.unwrap();
    shows(&terminal, "line 9\n").await;
    let stream = UnixStream::connect(&room.place.socket).await.unwrap();
    let thief = Window::greets_as(id, stream).await;
    drop(thief);
    shows(&terminal, "line 100").await;
    let text = terminal.screen_text();
    for number in 92..=100 {
        assert!(text.contains(&format!("line {number}")), "{text}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dead_host_ends_its_terminals_and_the_next_one_opens_in_a_new_host() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let (terminal, mut events) = link
        .opens(None, shell("echo here; sleep 600"))
        .await
        .unwrap();
    shows(&terminal, "here").await;
    let host = holder(&room.place).unwrap().unwrap();
    unsafe { libc::kill(i32::try_from(host).unwrap(), libc::SIGKILL) };
    assert_eq!(end_of(&mut events).await, None);
    assert!(
        terminal.screen_text().contains("here"),
        "its last words stay"
    );
    let (next, _events) = link
        .opens(None, shell("echo again; sleep 600"))
        .await
        .unwrap();
    shows(&next, "again").await;
    assert_ne!(holder(&room.place).unwrap(), Some(host));
}

#[tokio::test(flavor = "multi_thread")]
async fn what_cannot_be_started_is_told_with_its_reason() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let options = shell("true").in_directory("/nowhere/at/all");
    let error = link.opens(None, options).await.err().unwrap();
    assert!(error.contains("does not exist"), "{error}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_nobody_waited_for_does_not_stay_at_the_host() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let given_up = link.opens(None, shell("sleep 600"));
    assert!(timeout(Duration::ZERO, given_up).await.is_err());
    let (_next, _events) = link.opens(None, shell("sleep 600")).await.unwrap();
    let begun = Instant::now();
    loop {
        let known = Window::opens(&room).await.welcome.terminals;
        if known.iter().filter(|seen| seen.ended.is_none()).count() == 1 {
            break;
        }
        assert!(begun.elapsed() < PATIENCE, "{known:?}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_program_learns_the_colours_the_window_wears_now() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let script = "read go; stty raw -echo; printf '\\033]11;?\\007'; \
                  dd bs=1 count=24 2>/dev/null | tr -d '\\033\\007'; sleep 600";
    let options = shell(script);
    let mut palette = options.palette;
    let (terminal, _events) = link.opens(None, options).await.unwrap();
    palette.background = Rgb::new(0x12, 0x34, 0x56);
    terminal.set_palette(palette);
    terminal.send_text("go\r");
    shows(&terminal, "rgb:1212/3434/5656").await;
}
