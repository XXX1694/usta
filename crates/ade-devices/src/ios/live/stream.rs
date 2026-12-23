use std::io::{ErrorKind, Read};
use std::process::{Child, ChildStdout, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use ade_core::takes_nothing_along;

use super::axe::AxeHand;
use super::canvas::Canvas;
use super::fault::Fault;
use super::way::{End, Power, Running, Stage};
use crate::error::DeviceError;
use crate::live::{Act, Pace, Picture, Surface};
use crate::parting::joined;
use crate::program::Program;

const THREAD: &str = "usta-axe-stream";
const TURNING: &str = "usta-axe-turns";
const EVERY: &str = "30";
const FEW: &str = "5";
const LOOK_FOR_A_TURN: Duration = Duration::from_secs(1);
const CANVASES: usize = 3;
const LAST_WORDS: Duration = Duration::from_millis(1500);

type Shared = Arc<Mutex<AxeHand>>;

pub(super) struct Stream {
    axe: Program,
    udid: String,
    stage: Stage,
    size: (u32, u32),
    hand: Shared,
    over: Arc<AtomicBool>,
    flowing: Option<Flowing>,
}

struct Flowing {
    child: Child,
    reader: JoinHandle<()>,
    stopped: Arc<AtomicBool>,
}

impl Stream {
    pub(super) fn start(
        axe: Program,
        udid: &str,
        mut hand: AxeHand,
        pace: Pace,
        stage: Stage,
    ) -> Result<Self, DeviceError> {
        let size = hand.panel()?.native_pixels();
        stage.power(Power::On);
        let hand = Arc::new(Mutex::new(hand));
        let over = Arc::new(AtomicBool::new(false));
        let (turning, done) = (Arc::clone(&hand), Arc::clone(&over));
        thread::Builder::new()
            .name(TURNING.to_owned())
            .spawn(move || look_for_turns(&turning, &done))?;
        let mut stream = Self {
            axe,
            udid: udid.to_owned(),
            stage,
            size,
            hand,
            over,
            flowing: None,
        };
        stream.pace(pace)?;
        Ok(stream)
    }

    fn flow(&self, every: &str) -> Result<Flowing, DeviceError> {
        let words = [
            "stream-video",
            "--udid",
            self.udid.as_str(),
            "--format",
            "bgra",
            "--fps",
            every,
        ];
        let mut command = self.axe.command(&words);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = takes_nothing_along(&mut command).spawn()?;
        let Some(said) = child.stdout.take() else {
            return Err(DeviceError::Parse("axe has no pipe".to_owned()));
        };
        let stopped = Arc::new(AtomicBool::new(false));
        let (stage, size, silent) = (self.stage.clone(), self.size, Arc::clone(&stopped));
        let reader = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                let end = drawn(said, size, &stage);
                if !silent.load(Ordering::SeqCst) {
                    stage.ended(End::Broke(end.to_string()));
                }
            })?;
        Ok(Flowing {
            child,
            reader,
            stopped,
        })
    }

    fn dry_up(&mut self) {
        if let Some(mut flowing) = self.flowing.take() {
            flowing.stopped.store(true, Ordering::SeqCst);
            let _ = flowing.child.kill();
            let _ = flowing.child.wait();
            joined(flowing.reader, LAST_WORDS);
        }
    }
}

impl Running for Stream {
    fn pace(&mut self, pace: Pace) -> Result<(), DeviceError> {
        self.dry_up();
        let every = match pace {
            Pace::Full => EVERY,
            Pace::Low => FEW,
            Pace::Paused => return Ok(()),
        };
        self.flowing = Some(self.flow(every)?);
        Ok(())
    }

    fn carry(&mut self, act: Act) -> Result<(), DeviceError> {
        self.hand
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .carry(act)
    }

    fn stop(mut self: Box<Self>) {
        self.over.store(true, Ordering::SeqCst);
        self.dry_up();
    }
}

fn look_for_turns(hand: &Shared, over: &AtomicBool) {
    while !over.load(Ordering::SeqCst) {
        thread::sleep(LOOK_FOR_A_TURN);
        let looked = hand.lock().unwrap_or_else(PoisonError::into_inner).panel();
        if let Err(error) = looked {
            tracing::debug!(%error, "axe did not say how the simulator is turned");
        }
    }
}

fn drawn(mut said: ChildStdout, size: (u32, u32), stage: &Stage) -> Fault {
    let mut canvases = Vec::new();
    for _ in 0..CANVASES {
        match Canvas::blank(size) {
            Ok(canvas) => canvases.push(canvas),
            Err(fault) => return fault,
        }
    }
    let mut last: Option<Canvas> = None;
    let mut turn = stage.turns.now();
    loop {
        let mut canvas = canvases.remove(0);
        if let Err(error) = canvas.paint(|bytes| said.read_exact(bytes)) {
            return if error.kind() == ErrorKind::UnexpectedEof {
                Fault::Broken("the stream ended".to_owned())
            } else {
                Fault::Io(error)
            };
        }
        let now = stage.turns.now();
        let is_known = last.as_ref().is_some_and(|last| last.is_like(&canvas));
        if is_known && turn == now {
            canvases.push(canvas);
            continue;
        }
        turn = now;
        let picture = Picture::surface(Surface(canvas.share())).turned(now);
        stage.feed.show(picture);
        if let Some(before) = last.replace(canvas) {
            canvases.push(before);
        } else {
            stage.shown();
        }
    }
}
