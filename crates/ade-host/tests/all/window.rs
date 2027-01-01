use std::path::Path;
use std::time::{Duration, Instant};

use ade_core::{TerminalId, WindowId};
use ade_host::wire::{End, Hello, LedgerIs, PROTOCOL, Shown, Spawn, ToHost, ToWindow, Welcome};
use ade_host::{Frame, Place, reach};
use ade_terminal::{Command, Emulator, GridSize, SpawnOptions};
use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;

pub const PATIENCE: Duration = Duration::from_secs(60);
const LOOKS_AGAIN: Duration = Duration::from_secs(1);

pub fn program() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_usta-host"))
}

pub struct Room {
    pub folder: tempfile::TempDir,
    pub place: Place,
}

impl Room {
    pub fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let place = Place::of(folder.path());
        Self { folder, place }
    }

    pub fn keeping() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let place = Place::of(folder.path()).keeping(&folder.path().join("usta.db"));
        Self { folder, place }
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let _ = std::process::Command::new(program())
            .args(["stop", "--data"])
            .arg(self.folder.path())
            .output();
    }
}

pub struct Window {
    stream: UnixStream,
    pub welcome: Welcome,
}

pub fn shell(script: &str) -> SpawnOptions {
    SpawnOptions::new(Command::new("/bin/sh", ["-c", script])).with_size(GridSize::new(60, 10))
}

impl Window {
    pub async fn opens(room: &Room) -> Self {
        let stream = reach(&room.place, program()).await.unwrap();
        Self::greets(stream).await
    }

    pub async fn greets(stream: UnixStream) -> Self {
        Self::greets_as(WindowId::new(), stream).await
    }

    pub async fn greets_as(id: WindowId, stream: UnixStream) -> Self {
        let mut window = Self {
            stream,
            welcome: Welcome {
                protocol: PROTOCOL,
                build: String::new(),
                pid: 0,
                terminals: Vec::new(),
                heard: 0,
                refused: Vec::new(),
                ledger: LedgerIs::Nowhere,
                leaves_somebody: false,
                guests: 0,
            },
        };
        let ToWindow::Challenge(challenge) = window.hears().await else {
            panic!("no number");
        };
        let hello = Hello {
            protocol: PROTOCOL,
            build: "test".to_owned(),
            window: id,
            number: challenge.number,
        };
        window.says(ToHost::Hello(hello)).await;
        let ToWindow::Welcome(welcome) = window.hears().await else {
            panic!("no welcome");
        };
        window.welcome = welcome;
        window
    }

    pub async fn says(&mut self, said: ToHost) {
        let frame = said.frame().unwrap().bytes().unwrap();
        self.stream.write_all(&frame).await.unwrap();
    }

    pub async fn tries(&mut self, said: ToHost) -> bool {
        let frame = said.frame().unwrap().bytes().unwrap();
        let written = tokio::time::timeout(PATIENCE, self.stream.write_all(&frame));
        written.await.unwrap().is_ok()
    }

    pub async fn sends(&mut self, frame: &Frame) {
        let bytes = frame.bytes().unwrap();
        self.stream.write_all(&bytes).await.unwrap();
    }

    pub async fn hears(&mut self) -> ToWindow {
        let frame = tokio::time::timeout(PATIENCE, Frame::read(&mut self.stream));
        let frame = frame.await.unwrap().unwrap().expect("the host is there");
        ToWindow::read(&frame).unwrap().unwrap()
    }

    pub async fn is_shown_out(&mut self) {
        let left = async { while let Ok(Some(_)) = Frame::read(&mut self.stream).await {} };
        tokio::time::timeout(PATIENCE, left).await.unwrap();
    }

    pub async fn runs(&mut self, script: &str) -> Screen {
        let terminal = TerminalId::new();
        let spawn = Spawn::of(terminal, None, &shell(script));
        self.says(ToHost::Spawn(spawn)).await;
        self.shown(terminal).await
    }

    pub async fn attaches(&mut self, terminal: TerminalId) -> Screen {
        self.says(ToHost::Attach(terminal)).await;
        self.shown(terminal).await
    }

    pub async fn shown(&mut self, terminal: TerminalId) -> Screen {
        loop {
            match self.hears().await {
                ToWindow::Snapshot(shown, ansi) if shown.terminal == terminal => {
                    return Screen::of(shown, &ansi);
                }
                ToWindow::Refused(refusal) => panic!("refused: {}", refusal.why),
                _ => {}
            }
        }
    }

    pub async fn until(&mut self, screen: &mut Screen, words: &str) {
        let begun = Instant::now();
        while !screen.text().contains(words) {
            assert!(
                begun.elapsed() < PATIENCE,
                "no {words:?} in {}",
                screen.text()
            );
            screen.learns(self.hears().await);
        }
    }

    pub async fn until_while(
        &mut self,
        screen: &mut Screen,
        words: &str,
        mut how_far: impl FnMut() -> u64,
    ) {
        let (mut far, mut moved) = (how_far(), Instant::now());
        while !screen.text().contains(words) {
            let mut frame = std::pin::pin!(Frame::read(&mut self.stream));
            let said = loop {
                let said = tokio::time::timeout(LOOKS_AGAIN, frame.as_mut()).await;
                let now = how_far();
                if now != far {
                    (far, moved) = (now, Instant::now());
                }
                assert!(
                    moved.elapsed() < PATIENCE,
                    "no {words:?}, it stands at {far} in {}",
                    screen.text()
                );
                if let Ok(said) = said {
                    break said.unwrap().expect("the host is there");
                }
            };
            screen.learns(ToWindow::read(&said).unwrap().unwrap());
        }
    }

    pub async fn end_of(&mut self, screen: &mut Screen) -> End {
        while screen.ended.is_none() {
            screen.learns(self.hears().await);
        }
        screen.ended.unwrap()
    }
}

pub struct Screen {
    pub shown: Shown,
    pub emulator: Emulator,
    pub seq: u64,
    pub ended: Option<End>,
    pub snapshots: usize,
}

impl Screen {
    fn of(shown: Shown, ansi: &[u8]) -> Self {
        let mut emulator = Emulator::new(shown.size.into());
        emulator.feed(ansi);
        Self {
            seq: shown.seq,
            shown,
            emulator,
            ended: None,
            snapshots: 1,
        }
    }

    pub fn text(&self) -> String {
        self.emulator.whole_text()
    }

    pub fn history(&mut self) -> Vec<String> {
        let told = String::from_utf8(self.emulator.replay()).unwrap();
        told.split("\r\n").map(str::to_owned).collect()
    }

    pub fn learns(&mut self, said: ToWindow) {
        match said {
            ToWindow::Output(terminal, seq, bytes) if terminal == self.shown.terminal => {
                assert_eq!(seq, self.seq, "nothing is missing in between");
                self.seq += bytes.len() as u64;
                self.emulator.feed(bytes);
            }
            ToWindow::Snapshot(shown, ansi) if shown.terminal == self.shown.terminal => {
                let snapshots = self.snapshots + 1;
                *self = Self::of(shown, &ansi);
                self.snapshots = snapshots;
            }
            ToWindow::NotTyped(..) => panic!("something typed is lost"),
            ToWindow::Exited(terminal, end) if terminal == self.shown.terminal => {
                self.ended = Some(end);
            }
            ToWindow::Refused(refusal) => panic!("refused: {}", refusal.why),
            _ => {}
        }
    }
}
