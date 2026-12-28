use std::sync::Arc;
use std::task::{Context, Waker};
use std::time::{Duration, Instant};

use ade_core::{
    BusEvent, BusQueue, EventBus, SessionChange, Store, StoreAsk, TaskSession, WindowId,
};
use ade_git::Ports as _;
use ade_host::wire::LedgerIs;
use ade_host::{FarPorts, Link, holder};
use ade_terminal::{GridSize, Rgb, Terminal, TerminalEvent};
use serde_json::{Value, json};
use tokio::net::UnixStream;
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::window::{PATIENCE, Room, Window, program, shell};

pub fn links(room: &Room, window: WindowId) -> Link {
    let program = program().to_owned();
    Link::begins(
        &Handle::current(),
        room.place.clone(),
        program,
        window,
        None,
    )
}

pub async fn until(what: &str, mut is_so: impl FnMut() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "{what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

pub async fn shows(terminal: &Terminal, words: &str) {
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
    let (terminal, mut events) = link.opens(None, shell(script), Value::Null).await.unwrap();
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
        .opens(None, shell("echo stays; sleep 600"), Value::Null)
        .await
        .unwrap();
    let (closed, mut events) = link
        .opens(None, shell("sleep 600"), Value::Null)
        .await
        .unwrap();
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
    let (terminal, _events) = link.opens(None, shell(script), Value::Null).await.unwrap();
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
        .opens(None, shell("echo here; sleep 600"), Value::Null)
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
        .opens(None, shell("echo again; sleep 600"), Value::Null)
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
    let error = link.opens(None, options, Value::Null).await.err().unwrap();
    assert!(error.contains("does not exist"), "{error}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_cannot_stand_up_is_told_and_nothing_starts_behind_the_back() {
    let room = Room::new();
    let later = room.folder.path().join("usta-host");
    let place = room.place.clone();
    let link = Link::begins(
        &Handle::current(),
        place,
        later.clone(),
        WindowId::new(),
        None,
    );
    let mark = room.folder.path().join("mark");
    let script = format!("echo ran > '{}'; sleep 60", mark.display());
    let refused =
        tokio::time::timeout(PATIENCE, link.opens(None, shell(&script), Value::Null)).await;
    let why = refused.unwrap().err().unwrap();
    assert!(why.contains("did not start"), "{why}");
    assert!(link.trouble().borrow().is_some());
    std::os::unix::fs::symlink(program(), &later).unwrap();
    let mut trouble = link.trouble();
    let is_back = trouble.wait_for(Option::is_none);
    tokio::time::timeout(PATIENCE, is_back)
        .await
        .unwrap()
        .unwrap();
    let (terminal, _events) = link
        .opens(None, shell("echo now"), Value::Null)
        .await
        .unwrap();
    shows(&terminal, "now").await;
    assert!(!mark.exists(), "the refused one is not started later");
}

fn with_a_bus(room: &Room) -> (Link, EventBus) {
    let bus = EventBus::new(256);
    let program = program().to_owned();
    let place = room.place.clone();
    let id = WindowId::new();
    let link = Link::begins(&Handle::current(), place, program, id, Some(&bus));
    (link, bus)
}

async fn heard(queue: &mut BusQueue, wanted: impl Fn(&TaskSession) -> bool) -> TaskSession {
    loop {
        let event = tokio::time::timeout(PATIENCE, queue.recv()).await.unwrap();
        if let Some(BusEvent::Session(session)) = event
            && wanted(&session)
        {
            return TaskSession::clone(&session);
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_window_and_its_host_hear_each_other_and_the_host_writes() {
    let room = Room::keeping();
    let (link, bus) = with_a_bus(&room);
    let mut hears = bus.queue(|_| true);
    let session = TaskSession::new("Checkout", "", "/work/harbor");
    bus.publish_session(session.clone());
    let change = SessionChange::Model("Opus".to_owned());
    bus.publish(BusEvent::Change(session.id, Arc::new(change)));
    let changed = heard(&mut hears, |known| known.model.is_some()).await;
    assert_eq!(
        (changed.id, changed.model.as_deref()),
        (session.id, Some("Opus"))
    );

    let mut ledger = link.ledger();
    let open = ledger.wait_for(|ledger| *ledger == LedgerIs::Open);
    drop(tokio::time::timeout(PATIENCE, open).await.unwrap().unwrap());
    let reads = Store::open(room.place.store.as_ref().unwrap()).unwrap();
    until("the session to be written", || {
        let known = reads.session(session.id).unwrap();
        known.is_some_and(|known| known.model.is_some())
    })
    .await;
    let ask = StoreAsk::Delete {
        session: session.id,
    };
    assert_eq!(link.writes(ask).await, Ok(()));
    assert_eq!(reads.session(session.id).unwrap(), None);
    assert_eq!(*link.missed().borrow(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_was_said_to_a_dying_host_is_said_to_the_next_one() {
    let room = Room::keeping();
    let (link, bus) = with_a_bus(&room);
    let session = TaskSession::new("Checkout", "", "/work/harbor");
    let marks = |title: &str| {
        let mut marked = session.clone();
        marked.rename(title);
        StoreAsk::Marks {
            session: Box::new(marked),
        }
    };
    bus.publish_session(session.clone());
    link.writes(marks("Before")).await.unwrap();
    let host = holder(&room.place).unwrap().unwrap();
    unsafe { libc::kill(i32::try_from(host).unwrap(), libc::SIGSTOP) };
    let mut second = session.clone();
    second.id = ade_core::SessionId::new();
    bus.publish_session(second.clone());
    let asked = link.writes(marks("After"));
    let killed = async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        unsafe { libc::kill(i32::try_from(host).unwrap(), libc::SIGKILL) };
    };
    let (written, ()) = tokio::join!(asked, killed);
    assert_eq!(written, Ok(()));
    assert_ne!(holder(&room.place).unwrap(), Some(host));
    let reads = Store::open(room.place.store.as_ref().unwrap()).unwrap();
    let kept = reads.session(session.id).unwrap().unwrap();
    assert_eq!(kept.title, "After");
    until("the second session to be written", || {
        reads.session(second.id).unwrap().is_some()
    })
    .await;
    assert!(
        *link.missed().borrow() > 0,
        "the window reads the store anew"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_next_window_finds_what_the_last_one_left_running() {
    let room = Room::keeping();
    let session = ade_core::SessionId::new();
    {
        let (link, _bus) = with_a_bus(&room);
        let (about, script) = (
            json!({ "name": "Run" }),
            "echo left; read x; echo got $x; read y",
        );
        let opened = link.opens(Some(session), shell(script), about).await;
        shows(&opened.unwrap().0, "left").await;
    }
    let (link, _bus) = with_a_bus(&room);
    until("the host to be reached", || !link.there().is_empty()).await;
    let there = link.there();
    let [seen] = there.as_slice() else {
        panic!("one terminal: {there:?}");
    };
    assert_eq!(seen.session, Some(session));
    assert_eq!(seen.about["name"], "Run");
    assert_eq!(seen.ended, None);
    let (terminal, _events) = link.shows(seen.terminal, shell("")).await.unwrap();
    shows(&terminal, "left").await;
    terminal.send_text("word\r");
    shows(&terminal, "got word").await;
}

pub fn gives_up(asked: impl Future) {
    let mut asked = Box::pin(asked);
    let once = asked.as_mut().poll(&mut Context::from_waker(Waker::noop()));
    assert!(once.is_pending(), "nobody else runs in between");
}

#[tokio::test]
async fn a_terminal_nobody_waited_for_does_not_stay_at_the_host() {
    let room = Room::new();
    let link = links(&room, WindowId::new());
    gives_up(link.opens(None, shell("sleep 600"), Value::Null));
    let (_next, _events) = link
        .opens(None, shell("sleep 600"), Value::Null)
        .await
        .unwrap();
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
    let (terminal, _events) = link.opens(None, options, Value::Null).await.unwrap();
    palette.background = Rgb::new(0x12, 0x34, 0x56);
    terminal.set_palette(palette);
    terminal.send_text("go\r");
    shows(&terminal, "rgb:1212/3434/5656").await;
}

#[tokio::test]
async fn a_window_that_did_not_wait_ends_what_it_began_and_not_what_it_found() {
    let room = Room::new();
    let first = links(&room, WindowId::new());
    let (left, _events) = first
        .opens(None, shell("echo here; sleep 600"), Value::Null)
        .await
        .unwrap();
    shows(&left, "here").await;
    let second = links(&room, WindowId::new());
    until("the other window to see it", || !second.there().is_empty()).await;
    let found = second.there()[0].terminal;
    gives_up(second.shows(found, shell("")));
    let (_next, _events) = second
        .opens(None, shell("sleep 600"), Value::Null)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    left.send_text("still\r");
    shows(&left, "still").await;
    second.ends(found);
    until("it to end when the person closes it", || left.has_exited()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_ports_of_worktrees_are_lent_by_the_host_and_read_by_the_window() {
    let room = Room::keeping();
    let link = Arc::new(links(&room, WindowId::new()));
    let ledger = link.ledger();
    until("the history to open", || *ledger.borrow() == LedgerIs::Open).await;
    let reads = Arc::new(Store::open(&room.folder.path().join("usta.db")).unwrap());
    let copies = ["one", "two"].map(|name| room.folder.path().join(name));
    copies
        .iter()
        .for_each(|copy| std::fs::create_dir(copy).unwrap());
    let ports = FarPorts::through(link, Arc::clone(&reads));
    let lent = tokio::task::spawn_blocking(move || {
        let [one, two] = &copies;
        assert!(ports.lend(one, 42_000).unwrap());
        assert!(!ports.lend(two, 42_000).unwrap(), "another copy has it");
        let first = ade_git::port_of(&ports, one).unwrap().unwrap();
        let second = ade_git::port_of(&ports, two).unwrap().unwrap();
        ports.free(one).unwrap();
        (first.first, second.first, two.clone())
    });
    let (first, second, two) = tokio::time::timeout(PATIENCE, lent).await.unwrap().unwrap();
    assert_eq!(first, 42_000);
    assert_ne!(first, second);
    assert_eq!(reads.ports_lent().unwrap(), [(second, two)]);
}
