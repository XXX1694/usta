use std::net::Shutdown;
use std::os::unix::net;

use ade_terminal::{Command, Rgb, SpawnOptions, Terminal, TerminalEvent};

use super::*;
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
        speech: Speech::over(
            None,
            watch::Sender::default(),
            watch::Sender::new(LedgerIs::Nowhere),
            watch::Sender::default(),
            watch::Sender::default(),
        ),
        is_back: false,
        unsaid: Unsaid::default(),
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
        }],
        heard: 0,
        refused: Vec::new(),
        ledger: LedgerIs::Nowhere,
    }
}

#[tokio::test]
async fn a_word_that_did_not_go_out_is_told_back() {
    let mut broken = broken();
    let order = ToHost::Input(broken.terminal, b"make ship".to_vec());
    assert!(broken.holder.gives(&mut broken.to, order).await.is_err());
    let told = broken.events.try_recv().unwrap();
    assert_eq!(told, TerminalEvent::NotTyped(9));
    let known = welcome(broken.terminal, None);
    assert_eq!(
        broken.holder.unsaid.again(&known),
        [],
        "it is not typed later"
    );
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
