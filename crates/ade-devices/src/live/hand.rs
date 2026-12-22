use std::collections::VecDeque;
use std::sync::mpsc::{RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use tokio::sync::watch;

use super::ENDED;
use super::feed::Feed;
use super::hold::Hold;
use super::keys::Press;
use super::place::Place;
use super::wheel::Fingers;
use super::whose::Whose;
use crate::error::DeviceError;

const BEAT: Duration = Duration::from_micros(8_333);
const THREAD: &str = "usta-hand";
const PATIENCE: Duration = Duration::from_secs(10);
const THE_HAND: &str = "the hand of the live screen";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub phase: Phase,
    pub first: Place,
    pub second: Option<Place>,
}

impl Touch {
    pub fn one(phase: Phase, first: Place) -> Self {
        Self {
            phase,
            first,
            second: None,
        }
    }

    pub fn two(phase: Phase, first: Place, second: Place) -> Self {
        Self {
            phase,
            first,
            second: Some(second),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roll {
    Notch,
    Held,
    LetGo,
    Coasting,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wheel {
    pub at: Place,
    pub by: (f32, f32),
    pub roll: Roll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Home,
    Lock,
    Back,
    Recents,
    Louder,
    Quieter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Touch(Touch),
    Hover(Place),
    Wheel(Wheel),
    Text(String),
    Press(Press),
    Button(Button),
    Turn(Side),
}

impl Act {
    fn is_a_step(&self) -> bool {
        match self {
            Act::Touch(touch) => touch.phase == Phase::Move,
            Act::Wheel(wheel) => matches!(wheel.roll, Roll::Held | Roll::Notch | Roll::Coasting),
            Act::Hover(_) => true,
            _ => false,
        }
    }

    fn takes_the_screen(&self) -> bool {
        match self {
            Act::Touch(touch) => touch.phase != Phase::Cancel,
            Act::Wheel(wheel) => wheel.roll != Roll::Coasting,
            Act::Hover(_) => false,
            _ => true,
        }
    }

    fn settles(&self) -> bool {
        match self {
            Act::Touch(touch) => matches!(touch.phase, Phase::Up | Phase::Cancel),
            _ => !self.is_a_step(),
        }
    }

    fn takes_in(&mut self, newer: &Act) -> bool {
        match (self, newer) {
            (Act::Touch(waiting), Act::Touch(newer))
                if waiting.phase == Phase::Move && newer.phase == Phase::Move =>
            {
                *waiting = *newer;
                true
            }
            (Act::Hover(waiting), Act::Hover(newer)) => {
                *waiting = *newer;
                true
            }
            (Act::Wheel(waiting), Act::Wheel(newer)) if waiting.roll == newer.roll => {
                waiting.at = newer.at;
                waiting.by.0 += newer.by.0;
                waiting.by.1 += newer.by.1;
                true
            }
            (Act::Text(waiting), Act::Text(newer)) => {
                waiting.push_str(newer);
                true
            }
            _ => false,
        }
    }
}

type Carried = SyncSender<Result<(), DeviceError>>;

struct Queued {
    act: Act,
    carried: Option<Carried>,
}

#[derive(Default)]
struct Waiting {
    acts: VecDeque<Queued>,
    busy: bool,
    over: bool,
}

#[derive(Default)]
struct Queue {
    waiting: Mutex<Waiting>,
    heard: Condvar,
}

enum Next {
    Act(Queued),
    Quiet,
    Over,
}

impl Queue {
    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn put(&self, act: Act, carried: Option<Carried>) {
        let mut waiting = self.waiting();
        if waiting.over {
            return;
        }
        let taken_in = carried.is_none()
            && waiting
                .acts
                .back_mut()
                .is_some_and(|last| last.carried.is_none() && last.act.takes_in(&act));
        if !taken_in {
            waiting.acts.push_back(Queued { act, carried });
        }
        drop(waiting);
        self.heard.notify_all();
    }

    fn end(&self) {
        self.waiting().over = true;
        self.heard.notify_all();
    }

    fn next(&self, stepped: Instant, quiet_at: Option<Instant>) -> Next {
        let mut waiting = self.waiting();
        waiting.busy = false;
        loop {
            let now = Instant::now();
            let step_at = stepped + BEAT;
            let too_soon = !waiting.over
                && waiting.acts.len() == 1
                && waiting
                    .acts
                    .front()
                    .is_some_and(|next| next.carried.is_none() && next.act.is_a_step())
                && now < step_at;
            if !too_soon && let Some(act) = waiting.acts.pop_front() {
                waiting.busy = true;
                return Next::Act(act);
            }
            if waiting.over {
                return Next::Over;
            }
            let until = if too_soon { Some(step_at) } else { quiet_at };
            let Some(until) = until else {
                waiting = self
                    .heard
                    .wait(waiting)
                    .unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            if until <= now {
                return Next::Quiet;
            }
            waiting = self
                .heard
                .wait_timeout(waiting, until - now)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

#[derive(Clone)]
pub struct Hand {
    queue: Arc<Queue>,
    hold: Hold,
    trouble: watch::Sender<Option<String>>,
}

impl Hand {
    pub(super) fn over(
        feed: Feed,
        hold: Hold,
        carry: impl FnMut(Act, &Feed) -> Result<(), DeviceError> + Send + 'static,
    ) -> Self {
        let hand = Self {
            queue: Arc::default(),
            hold,
            trouble: watch::channel(None).0,
        };
        let whose = Whose::by(hand.hold.clone());
        let (queue, trouble) = (Arc::clone(&hand.queue), hand.trouble.clone());
        let working = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || work(&queue, &trouble, &feed, whose, carry));
        if let Err(error) = working {
            tracing::error!(%error, "the hand of a live screen has no thread");
            hand.trouble.send_replace(Some(error.to_string()));
        }
        hand
    }

    pub fn send(&self, act: Act) {
        if let Act::Touch(touch) = &act {
            let down = matches!(touch.phase, Phase::Down | Phase::Move);
            self.hold.finger(down);
        }
        if act.takes_the_screen() {
            self.hold.touched();
        }
        self.queue.put(act, None);
    }

    pub fn turn_for_usta(&self, side: Side) {
        self.queue.put(Act::Turn(side), None);
    }

    pub(super) fn carry_for_usta(&self, act: Act) -> Result<(), DeviceError> {
        let (carried, answer) = sync_channel(1);
        self.queue.put(act, Some(carried));
        match answer.recv_timeout(PATIENCE) {
            Ok(answer) => answer,
            Err(RecvTimeoutError::Disconnected) => Err(DeviceError::Refused(ENDED.to_owned())),
            Err(RecvTimeoutError::Timeout) => Err(DeviceError::TimedOut(THE_HAND.to_owned())),
        }
    }

    pub(super) fn hold(&self) -> &Hold {
        &self.hold
    }

    pub fn let_go(&self) {
        self.send(Act::Touch(Touch::one(Phase::Cancel, Place::MIDDLE)));
    }

    pub fn is_idle(&self) -> bool {
        let waiting = self.queue.waiting();
        waiting.acts.is_empty() && !waiting.busy
    }

    pub fn trouble(&self) -> watch::Receiver<Option<String>> {
        self.trouble.subscribe()
    }

    pub(super) fn close(&self) {
        self.queue.end();
    }
}

fn work(
    queue: &Queue,
    trouble: &watch::Sender<Option<String>>,
    feed: &Feed,
    mut whose: Whose,
    mut carry: impl FnMut(Act, &Feed) -> Result<(), DeviceError>,
) {
    let mut fingers = Fingers::default();
    let mut stepped = Instant::now();
    loop {
        let grip = feed.source().grip;
        let (acts, over) = match queue.next(stepped, fingers.quiet_at()) {
            Next::Act(Queued {
                act,
                carried: Some(carried),
            }) => {
                let done = whose.may_usta(&act).and_then(|()| {
                    carry(act.clone(), feed)?;
                    whose.usta_did(&act);
                    Ok(())
                });
                let _ = carried.send(done);
                continue;
            }
            Next::Act(Queued { act, .. }) => {
                if act.is_a_step() {
                    stepped = Instant::now();
                }
                (fingers.sorted(act, &grip), false)
            }
            Next::Quiet => (fingers.quiet(), false),
            Next::Over => (fingers.lifted(), true),
        };
        for act in acts {
            if let Some(lift) = whose.makes_way_for(&act) {
                let _ = carry(lift, feed);
            }
            let settles = act.settles();
            match carry(act, feed) {
                Ok(()) if settles => told(trouble, None),
                Ok(()) => {}
                Err(error) => told(trouble, Some(error.to_string())),
            }
        }
        if over {
            return;
        }
    }
}

fn told(trouble: &watch::Sender<Option<String>>, now: Option<String>) {
    trouble.send_if_modified(|known| {
        let news = *known != now;
        if news {
            if let Some(why) = &now {
                tracing::warn!(why, "a touch did not reach the device");
            }
            *known = now;
        }
        news
    });
}
