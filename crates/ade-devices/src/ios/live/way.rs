use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

pub(super) use crate::ios::devices::Power;

use crate::error::DeviceError;
use crate::live::{Act, Feed, Grip, Pace, Phase, Touch, Turn, Wish};

const NOT_NOW: &str = "The screen is not connected right now.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Own,
    Stream,
    Shots,
}

impl Way {
    pub(super) fn name(self) -> &'static str {
        match self {
            Way::Own => "The simulator's own screen",
            Way::Stream => "AXe's video stream",
            Way::Shots => "Screenshots",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum End {
    Unfit(String),
    Broke(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Event {
    Wished(Wish),
    Power { run: u32, power: Power },
    Shown { run: u32 },
    Ended { run: u32, end: End },
}

#[derive(Clone)]
pub(super) struct Stage {
    pub feed: Feed,
    pub turns: Turns,
    pub tell: Sender<Event>,
    pub run: u32,
}

impl Stage {
    pub(super) fn shown(&self) {
        let _ = self.tell.send(Event::Shown { run: self.run });
    }

    pub(super) fn power(&self, power: Power) {
        let _ = self.tell.send(Event::Power {
            run: self.run,
            power,
        });
    }

    pub(super) fn ended(&self, end: End) {
        let _ = self.tell.send(Event::Ended { run: self.run, end });
    }
}

pub(super) trait Running: Send {
    fn pace(&mut self, pace: Pace) -> Result<(), DeviceError>;

    fn carry(&mut self, act: Act) -> Result<(), DeviceError>;

    fn stop(self: Box<Self>);
}

pub(super) trait Backstage: Send {
    fn ways(&self) -> Vec<(Way, Grip)>;

    fn start(&mut self, way: Way, pace: Pace, stage: Stage) -> Result<Box<dyn Running>, End>;

    fn power(&mut self) -> Power;
}

#[derive(Clone, Default)]
pub(super) struct Turns(Arc<AtomicU8>);

impl Turns {
    pub(super) fn now(&self) -> Turn {
        match self.0.load(Ordering::Relaxed) {
            1 => Turn::Quarter,
            2 => Turn::Half,
            3 => Turn::ThreeQuarters,
            _ => Turn::Upright,
        }
    }

    pub(super) fn set(&self, turn: Turn) {
        let number = match turn {
            Turn::Upright => 0,
            Turn::Quarter => 1,
            Turn::Half => 2,
            Turn::ThreeQuarters => 3,
        };
        self.0.store(number, Ordering::Relaxed);
    }
}

#[derive(Default)]
struct Grasp {
    running: Option<Box<dyn Running>>,
    down: Option<Touch>,
    lost: bool,
}

#[derive(Clone, Default)]
pub(super) struct Grasped(Arc<Mutex<Grasp>>);

impl Grasped {
    fn lock(&self) -> MutexGuard<'_, Grasp> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn hold(&self, running: Box<dyn Running>) {
        self.lock().running = Some(running);
    }

    pub(super) fn drop_it(&self) {
        let mut grasp = self.lock();
        if let Some(running) = grasp.running.take() {
            grasp.lost |= grasp.down.is_some();
            drop(grasp);
            running.stop();
        }
    }

    pub(super) fn is_held(&self) -> bool {
        self.lock().running.is_some()
    }

    pub(super) fn pace(&self, pace: Pace) -> Result<(), DeviceError> {
        match self.lock().running.as_mut() {
            Some(running) => running.pace(pace),
            None => Ok(()),
        }
    }

    pub(super) fn lift_what_was_lost(&self) {
        let mut grasp = self.lock();
        if !grasp.lost {
            return;
        }
        grasp.lost = false;
        let lift = grasp.down.take().map(|touch| Touch {
            phase: Phase::Cancel,
            ..touch
        });
        if let (Some(running), Some(lift)) = (grasp.running.as_mut(), lift) {
            let _ = running.carry(Act::Touch(lift));
        }
    }

    pub(super) fn carry(&self, act: Act, feed: &Feed) -> Result<(), DeviceError> {
        let mut grasp = self.lock();
        if let Act::Touch(touch) = &act {
            match touch.phase {
                Phase::Down => {
                    grasp.down = Some(*touch);
                    grasp.lost = false;
                }
                Phase::Move | Phase::Up | Phase::Cancel if grasp.down.is_none() || grasp.lost => {
                    return Ok(());
                }
                Phase::Move => grasp.down = Some(*touch),
                Phase::Up | Phase::Cancel => grasp.down = None,
            }
        }
        match grasp.running.as_mut() {
            Some(running) => running.carry(act),
            None if feed.is_over() => Ok(()),
            None => {
                if matches!(act, Act::Touch(_)) {
                    grasp.down = None;
                }
                Err(DeviceError::Refused(NOT_NOW.to_owned()))
            }
        }
    }
}
