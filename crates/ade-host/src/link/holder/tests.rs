use std::collections::HashMap;
use std::net::Shutdown;
use std::os::unix::net;
use std::sync::Mutex;

use ade_core::strangers::Strangers;
use ade_core::{BusEvent, EventBus, ProjectId, QueueDo, QueueDraft, SessionId, UserReply};
use ade_terminal::{Command, Rgb, SpawnOptions, Terminal, TerminalEvent};
use serde_json::Value;

use super::*;
use crate::link::ends::Kept;
use crate::link::speech::Tells;
use crate::wire::{End, LedgerIs, Seen, Spawn};

struct Broken {
    holder: Holder,
    to: OwnedWriteHalf,
    terminal: TerminalId,
    _shown: Terminal,
    events: mpsc::UnboundedReceiver<TerminalEvent>,
}

fn options() -> SpawnOptions {
    SpawnOptions::new(Command::new("/bin/sh", ["-c", "true"]))
}

fn broken() -> Broken {
    let terminal = TerminalId::new();
    let (shown, end, events) = Terminal::far(options(), |_| true);
    let kept = Kept {
        end,
        begins: None,
        is_told: true,
    };
    let holder = Holder {
        place: Place::of(std::path::Path::new("/nowhere")),
        program: PathBuf::new(),
        window: WindowId::new(),
        ends: Arc::new(Mutex::new(HashMap::from([(terminal, kept)]))),
        given: mpsc::unbounded_channel().1,
        flushed: mpsc::unbounded_channel().1,
        tells: watch::Sender::new(None),
        tells_there: watch::Sender::default(),
        speech: Speech::over(None, Tells::default()),
        lent: Lent::default(),
        is_back: false,
        stops: None,
        was_renewed: false,
        is_earlier: false,
        looks_left: 0,
        unsaid: Unsaid::default(),
        queue: Queue::default(),
    };
    let (ours, _theirs) = net::UnixStream::pair().unwrap();
    ours.shutdown(Shutdown::Write).unwrap();
    ours.set_nonblocking(true).unwrap();
    let ours = UnixStream::from_std(ours).unwrap();
    Broken {
        holder,
        to: ours.into_split().1,
        terminal,
        _shown: shown,
        events,
    }
}

fn welcome(terminal: TerminalId, ended: Option<End>) -> Welcome {
    let size = options().size.into();
    Welcome {
        protocol: PROTOCOL,
        build: String::new(),
        pid: 1,
        terminals: vec![Seen {
            terminal,
            session: None,
            title: None,
            size,
            ended,
            about: Value::Null,
        }],
        heard: 0,
        refused: Vec::new(),
        ledger: LedgerIs::Nowhere,
        leaves_somebody: false,
        guests: 0,
    }
}

#[tokio::test]
async fn a_word_that_did_not_go_out_waits_a_moment_and_is_told_back_then() {
    let mut broken = broken();
    let word = |text: &str| ToHost::Input(broken.terminal, text.as_bytes().to_vec());
    let (first, second) = (word("make "), word("ship"));
    let said = broken.holder.gives(&mut broken.to, first.clone()).await;
    assert!(said.is_err());
    broken.holder.puts_by(Order::Say(second.clone()));
    let known = welcome(broken.terminal, None);
    assert_eq!(broken.holder.unsaid.again(&known), [first, second.clone()]);

    broken.holder.puts_by(Order::Say(second));
    broken
        .holder
        .was_tried(2, StoreTrouble::HostIsSilent, "nobody is there");
    assert!(broken.events.try_recv().is_err(), "it may still come back");
    broken
        .holder
        .was_tried(3, StoreTrouble::HostIsSilent, "nobody is there");
    let told = broken.events.try_recv().unwrap();
    assert_eq!(told, TerminalEvent::NotTyped(4));
    assert_eq!(broken.holder.unsaid.again(&known), []);
    let ended = broken.events.try_recv().unwrap();
    assert_eq!(ended, TerminalEvent::Exited(None), "its host is no more");
}

#[tokio::test]
async fn a_host_signed_by_somebody_else_is_named_and_not_called_silent() {
    let mut broken = broken();
    let tells = Tells::default();
    let ledger = tells.ledger.subscribe();
    broken.holder.speech = Speech::over(None, tells);
    let foreign = StoreTrouble::HostIsForeign;
    broken.holder.was_tried(2, foreign, "a stranger");
    assert_eq!(*ledger.borrow(), LedgerIs::Opening { copies: false });
    broken.holder.was_tried(3, foreign, "a stranger");
    let known = ledger.borrow().clone();
    assert!(matches!(known, LedgerIs::Shut(shut) if shut.trouble == foreign));
}

#[tokio::test]
async fn a_tab_does_not_wait_for_a_host_that_speaks_otherwise() {
    let mut broken = broken();
    let (begins, begun) = oneshot::channel();
    if let Some(kept) = held(&broken.holder.ends).get_mut(&broken.terminal) {
        kept.begins = Some(begins);
    }
    let earlier = welcome(broken.terminal, None);
    let said = broken.holder.speaks_otherwise(&earlier);
    assert_eq!(begun.await.unwrap(), Err(said));
}

#[tokio::test]
async fn a_list_is_refused_at_once_while_an_earlier_host_is_there() {
    let mut broken = broken();
    let (orders, given) = mpsc::unbounded_channel();
    broken.holder.given = given;
    let list = vec![QueueDraft::new(ProjectId::new(), "Round the total")];
    let several = QueueAsk::new(QueueDo::Several(list));
    let (before, mut told_before) = oneshot::channel();
    broken.holder.puts_by(Order::Queue(several, before));
    let list = vec![QueueDraft::new(ProjectId::new(), "Name the port")];
    let several = QueueAsk::new(QueueDo::Several(list));
    let (now, mut told_now) = oneshot::channel();
    orders.send(Order::Queue(several, now)).ok().unwrap();
    orders.send(Order::LetGo).ok().unwrap();

    let (ours, theirs) = UnixStream::pair().unwrap();
    let mut earlier = welcome(broken.terminal, None);
    earlier.build = "0.0.1".to_owned();
    broken.holder.talks(ours, earlier).await.unwrap();

    let refused = Ok(Err(DraftRefused::HostIsEarlier));
    assert_eq!(told_before.try_recv(), refused);
    assert_eq!(told_now.try_recv(), refused);
    let (mut from, _to) = theirs.into_split();
    let mut kinds = Vec::new();
    while let Ok(Some(frame)) = Frame::read(&mut from).await {
        kinds.push(ToHost::read(&frame).unwrap());
    }
    let is_an_ask = |said: &Option<ToHost>| matches!(said, Some(ToHost::Queue(_)));
    assert!(!kinds.iter().any(is_an_ask), "{kinds:?}");
}

#[tokio::test]
async fn too_much_is_not_kept_for_later() {
    let mut broken = broken();
    let page = |letter: u8| ToHost::Input(broken.terminal, vec![letter; 700 * 1024]);
    let (first, second) = (page(b'a'), page(b'b'));
    broken.holder.puts_by(Order::Say(first.clone()));
    broken.holder.puts_by(Order::Say(second));
    let told = broken.events.try_recv().unwrap();
    assert_eq!(told, TerminalEvent::NotTyped(700 * 1024));
    let known = welcome(broken.terminal, None);
    assert_eq!(broken.holder.unsaid.again(&known), [first]);
}

#[tokio::test]
async fn a_link_that_was_dropped_does_not_knock_for_ever() {
    let broken = broken();
    let begun = std::time::Instant::now();
    broken.holder.holds().await;
    assert!(begun.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn an_end_is_asked_for_again_until_the_program_is_gone() {
    let mut broken = broken();
    let end = ToHost::End(broken.terminal);
    assert!(
        broken
            .holder
            .gives(&mut broken.to, end.clone())
            .await
            .is_err()
    );
    let alive = welcome(broken.terminal, None);
    let end = [end];
    assert_eq!(broken.holder.unsaid.again(&alive), end);
    assert_eq!(broken.holder.unsaid.again(&alive), end, "until it is gone");
    let ended = End {
        code: Some(0),
        signal: None,
        by_usta: false,
    };
    let known = welcome(broken.terminal, Some(ended));
    assert_eq!(broken.holder.unsaid.again(&known), []);
}

#[tokio::test]
async fn a_terminal_that_was_not_asked_for_is_asked_for_by_the_next_host() {
    let mut broken = broken();
    let spawn = ToHost::Spawn(Spawn::of(broken.terminal, None, &options()));
    held(&broken.holder.ends)
        .get_mut(&broken.terminal)
        .unwrap()
        .is_told = false;
    assert!(
        broken
            .holder
            .gives(&mut broken.to, spawn.clone())
            .await
            .is_err()
    );
    let empty = Welcome {
        terminals: Vec::new(),
        ..welcome(broken.terminal, None)
    };
    assert_eq!(broken.holder.still_there(&empty), []);
    assert_eq!(broken.holder.unsaid.again(&empty), [spawn]);
    assert_eq!(broken.holder.unsaid.again(&empty), [], "once");
}

#[tokio::test]
async fn the_colours_are_said_once_and_again_to_the_next_host() {
    let mut broken = broken();
    let mut palette = options().palette;
    palette.background = Rgb::new(1, 2, 3);
    let colours = ToHost::Palette(palette.into());
    assert!(broken.holder.fits(&colours));
    let said = broken.holder.gives(&mut broken.to, colours.clone()).await;
    assert!(said.is_err());
    assert!(!broken.holder.fits(&colours), "every tab says the same");
    let known = welcome(broken.terminal, None);
    assert_eq!(broken.holder.unsaid.again(&known), [colours]);
}

#[tokio::test]
async fn a_mark_said_before_the_typing_is_heard_before_it() {
    let bus = EventBus::default();
    let mut broken = broken();
    broken.holder.speech = Speech::over(Some(&bus), Tells::default());
    bus.publish_reply(UserReply::HasTextOf {
        session_id: SessionId::new(),
        strangers: Strangers::person("devon"),
    });
    let word = ToHost::Input(broken.terminal, b"go on".to_vec());
    broken.holder.puts_by(Order::Say(word.clone()));

    let (ours, theirs) = UnixStream::pair().unwrap();
    let (_kept, mut to) = ours.into_split();
    let known = welcome(broken.terminal, None);
    for order in broken.holder.unsaid.again(&known) {
        broken.holder.gives(&mut to, order).await.unwrap();
    }
    let (mut from, _open) = theirs.into_split();
    let mut heard = Vec::new();
    for _ in 0..2 {
        let frame = Frame::read(&mut from).await.unwrap().unwrap();
        heard.push(ToHost::read(&frame).unwrap().unwrap());
    }
    let ToHost::Publish(1, written) = &heard[0] else {
        panic!("{heard:?}");
    };
    let BusEvent::Reply(mark) = ade_core::wire::read(written).unwrap() else {
        panic!("{written:?}");
    };
    assert!(matches!(&*mark, UserReply::HasTextOf { .. }), "{mark:?}");
    assert_eq!(heard[1], word);
}
