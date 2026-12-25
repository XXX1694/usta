use ade_core::{StoreTrouble, WindowId};
use ade_host::wire::{LedgerIs, ToHost};
use ade_host::{holder, is_held};
use serde_json::Value;
use tokio::time::timeout;

use crate::ends::lives;
use crate::link::{gives_up, links, shows, until};
use crate::window::{PATIENCE, Room, Window, shell};

fn freezes(room: &Room) -> u32 {
    let host = holder(&room.place).unwrap().unwrap();
    let process = i32::try_from(host).unwrap();
    assert_eq!(unsafe { libc::kill(process, libc::SIGSTOP) }, 0);
    host
}

#[tokio::test(flavor = "multi_thread")]
async fn a_window_hears_that_its_host_is_silent_and_starts_another() {
    let room = Room::keeping();
    drop(Window::opens(&room).await);
    let frozen = freezes(&room);
    let link = links(&room, WindowId::new());
    let mut ledger = link.ledger();
    let is_silent = |it: &LedgerIs| matches!(it, LedgerIs::Shut(shut) if shut.trouble == StoreTrouble::HostIsSilent);
    let told = timeout(PATIENCE, ledger.wait_for(is_silent)).await;
    drop(told.unwrap().unwrap());
    assert!(link.starts_over().await);
    let opens = timeout(PATIENCE, ledger.wait_for(|it| *it == LedgerIs::Open)).await;
    drop(opens.unwrap().unwrap());
    let another = holder(&room.place).unwrap();
    assert!(another.is_some_and(|host| host != frozen), "{another:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_does_not_say_it_stopped_is_ended_from_outside() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let script = "echo \"pid $$ .\"; sleep 600";
    let (terminal, _events) = link.opens(None, shell(script), Value::Null).await.unwrap();
    shows(&terminal, " .").await;
    let screen = terminal.screen_text();
    let agent = screen.split_whitespace().nth(1).unwrap().to_owned();
    assert!(lives(&agent));
    freezes(&room);
    assert!(link.stops_all(false).await);
    until("its agent to end", || !lives(&agent)).await;
    until("nobody to stand there", || !is_held(&room.place).unwrap()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_stops_says_so_and_is_not_started_again() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let quiet = shell("echo here; sleep 600");
    let (terminal, _events) = link.opens(None, quiet, Value::Null).await.unwrap();
    shows(&terminal, "here").await;
    assert!(link.stops_all(false).await);
    until("the host to go", || !is_held(&room.place).unwrap()).await;
}

#[tokio::test]
async fn an_agent_that_is_still_opened_when_the_person_leaves_goes_on() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let first = shell("echo here; sleep 600");
    let (terminal, _events) = link.opens(None, first, Value::Null).await.unwrap();
    shows(&terminal, "here").await;
    link.leaves_all_working();
    gives_up(link.opens(None, shell("sleep 600"), Value::Null));
    let (_last, _events) = link
        .opens(None, shell("sleep 600"), Value::Null)
        .await
        .unwrap();
    let there = Window::opens(&room).await.welcome.terminals;
    let live = there.iter().filter(|seen| seen.ended.is_none());
    assert_eq!(live.count(), 3, "{there:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_of_an_earlier_schema_goes_as_soon_as_its_agents_have_ended() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let agent = shell("echo here; sleep 600");
    let (terminal, _events) = link.opens(None, agent, Value::Null).await.unwrap();
    shows(&terminal, "here").await;
    let first = holder(&room.place).unwrap().unwrap();
    link.is_earlier();
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    let stays = holder(&room.place).unwrap();
    assert_eq!(stays, Some(first), "an agent works there");

    drop(terminal);
    link.leaves_all_working();
    let mut others = Window::opens(&room).await;
    let seen = others.welcome.terminals[0].terminal;
    others.says(ToHost::End(seen)).await;
    link.is_earlier();
    until("another host to stand there", || {
        holder(&room.place)
            .unwrap()
            .is_some_and(|host| host != first)
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_knows_how_many_live_there_or_that_it_does_not_know() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    let agent = shell("echo here; sleep 600");
    let (terminal, _events) = link.opens(None, agent, Value::Null).await.unwrap();
    shows(&terminal, "here").await;
    let next = links(&room, WindowId::new());
    until("the next window to know", || next.living() == Some(1)).await;
    freezes(&room);
    let last = links(&room, WindowId::new());
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert_eq!(last.living(), None);
}
