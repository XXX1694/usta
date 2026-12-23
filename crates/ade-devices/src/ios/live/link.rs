use std::io::{BufRead, BufReader, ErrorKind, Read};
use std::process::{Child, ChildStderr, ChildStdin, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ade_core::takes_nothing_along;
use objc2_core_foundation::CFRetained;
use objc2_io_surface::IOSurfaceRef;

use super::clock::{instant_of, nanos};
use super::fault::Fault;
use super::own::{Layout, OwnHand, turn_of};
use super::port::Inbox;
use super::way::{End, Power, Running, Stage};
use super::wire::Told;
use crate::error::DeviceError;
use crate::ios::clipboard::Clipboard;
use crate::live::{Act, Pace, Picture, Surface};
use crate::parting::joined;
use crate::program::Program;

const THREAD: &str = "usta-simulator-screen";
const SURFACE_PATIENCE_MS: u32 = 2000;
const LAST_WORDS: Duration = Duration::from_millis(1500);
const LOOK: Duration = Duration::from_millis(20);
const STOPPED: &str = "its helper stopped";
const NOTE: &str = "note: ";

static PORTS: AtomicU64 = AtomicU64::new(0);

pub(super) struct Helper {
    child: Child,
    hand: OwnHand<ChildStdin>,
    reader: Option<JoinHandle<()>>,
}

pub(super) struct Wanted<'a> {
    pub program: &'a Program,
    pub udid: &'a str,
    pub clipboard: Clipboard,
    pub has_latin_keys: Layout,
    pub turns_over: bool,
}

impl Helper {
    pub(super) fn start(wanted: Wanted<'_>, pace: Pace, stage: Stage) -> Result<Self, Fault> {
        let name = port_name()?;
        let inbox = Inbox::open(&name)?;
        let mut command = wanted.program.command(&[wanted.udid, &name]);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = takes_nothing_along(&mut command).spawn()?;
        let last_words = child.stderr.take().map(overheard);
        let (Some(pipe), Some(said)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(Fault::Broken("the helper has no pipes".to_owned()));
        };
        let mut hand = OwnHand::over(
            pipe,
            stage.turns.clone(),
            wanted.clipboard,
            wanted.has_latin_keys,
            wanted.turns_over,
        );
        let mut ear = Ear {
            inbox,
            helper: child.id(),
            stage,
            surface: None,
            is_shown: false,
        };
        let reader = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                let end = match ear.listen(BufReader::new(said)) {
                    Some(end) => end,
                    None => End::Broke(stopped(last_words)),
                };
                ear.stage.ended(end);
            })?;
        if pace != Pace::Full {
            hand.pace(pace)
                .map_err(|error| Fault::Broken(error.to_string()))?;
        }
        Ok(Self {
            child,
            hand,
            reader: Some(reader),
        })
    }
}

impl Running for Helper {
    fn pace(&mut self, pace: Pace) -> Result<(), DeviceError> {
        self.hand.pace(pace)
    }

    fn carry(&mut self, act: Act) -> Result<(), DeviceError> {
        self.hand.carry(act)
    }

    fn stop(self: Box<Self>) {
        let Self {
            mut child,
            hand,
            reader,
        } = *self;
        drop(hand);
        see_out(&mut child);
        if let Some(reader) = reader {
            joined(reader, LAST_WORDS);
        }
    }
}

fn see_out(child: &mut Child) {
    let deadline = Instant::now() + LAST_WORDS;
    while matches!(child.try_wait(), Ok(None)) {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return;
        }
        thread::sleep(LOOK);
    }
}

fn overheard(said: ChildStderr) -> JoinHandle<Option<String>> {
    thread::spawn(move || {
        let lines = BufReader::new(said).lines().map_while(Result::ok);
        lines
            .filter(|line| !line.trim().is_empty() && !line.starts_with(NOTE))
            .last()
    })
}

fn stopped(last_words: Option<JoinHandle<Option<String>>>) -> String {
    match last_words.and_then(|words| joined(words, LAST_WORDS).flatten()) {
        Some(words) => format!("{STOPPED}, its last words were: {}", words.trim()),
        None => STOPPED.to_owned(),
    }
}

fn port_name() -> Result<String, Fault> {
    let mut chance = [0; 16];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut chance)?;
    let number = PORTS.fetch_add(1, Ordering::Relaxed);
    Ok(format!(
        "dev.usta.screen.{}.{number}.{:032x}",
        std::process::id(),
        u128::from_le_bytes(chance)
    ))
}

struct Ear {
    inbox: Inbox,
    helper: u32,
    stage: Stage,
    surface: Option<Surface>,
    is_shown: bool,
}

impl Ear {
    fn listen(&mut self, mut said: impl Read) -> Option<End> {
        loop {
            let told = match Told::read(&mut said) {
                Ok(told) => told,
                Err(error) if error.kind() == ErrorKind::UnexpectedEof => return None,
                Err(error) => return Some(End::Broke(error.to_string())),
            };
            match told {
                Told::Frame { at, .. } => self.show(at),
                Told::Surface => match self.taken() {
                    Ok(surface) => {
                        self.surface = Some(Surface(surface));
                        self.show(nanos());
                    }
                    Err(fault) => return Some(End::Broke(fault.to_string())),
                },
                Told::Gone => {
                    self.surface = None;
                    self.is_shown = false;
                }
                Told::Turned(orientation) => self.turned(orientation),
                Told::State(state) => self.powered(state),
                Told::Unfit(why) => return Some(End::Unfit(why)),
                Told::Broken(why) => return Some(End::Broke(why)),
            }
        }
    }

    fn taken(&self) -> Result<CFRetained<IOSurfaceRef>, Fault> {
        self.inbox.surface_from(self.helper, SURFACE_PATIENCE_MS)
    }

    fn show(&mut self, at: u64) {
        let Some(surface) = &self.surface else {
            return;
        };
        let picture = Picture::surface(surface.clone())
            .turned(self.stage.turns.now())
            .taken_at(instant_of(at));
        self.stage.feed.show(picture);
        if !self.is_shown {
            self.is_shown = true;
            self.stage.shown();
        }
    }

    fn turned(&mut self, orientation: u32) {
        let Some(turn) = turn_of(orientation) else {
            return;
        };
        let before = self.stage.turns.now();
        self.stage.turns.set(turn);
        if turn != before {
            self.show(nanos());
        }
    }

    fn powered(&mut self, state: u32) {
        let power = match state {
            2 => Power::Starting,
            3 => Power::On,
            _ => Power::Off,
        };
        self.stage.power(power);
    }
}
