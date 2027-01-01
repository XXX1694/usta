use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use super::bell::Bell;
use super::feed::Feed;
use super::hand::{Act, Button, Phase, Touch};
use super::keys::{Key, Press};
use super::picture::Picture;
use super::place::Place;
use super::{Grip, Live, Pace, Source, State};
use crate::device::{self, Device, Target};
use crate::error::DeviceError;
use crate::frame::Frame;

const NAME: &str = "Screenshots";
const THREAD: &str = "usta-screenshots";
const FULL: Duration = Duration::from_millis(120);
const LOW: Duration = Duration::from_secs(1);
const ASLEEP: Duration = Duration::from_secs(3600);
const STILL: f32 = 0.015;
const PATIENCE: u32 = 3;

type Shared = Arc<Mutex<Box<dyn Device>>>;

type Carry = Box<dyn FnMut(Act, &Feed) -> Result<(), DeviceError> + Send>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Shift {
    #[default]
    Works,
    StandsAside,
    IsOver,
}

#[derive(Default)]
struct Relief {
    shift: Mutex<Shift>,
    bell: Arc<Bell>,
}

impl Relief {
    fn shift(&self) -> MutexGuard<'_, Shift> {
        self.shift.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn turns(&self, shift: Shift) {
        *self.shift() = shift;
        self.bell.ring();
    }
}

pub(crate) struct StandIn {
    feed: Feed,
    way: Arc<Mutex<Carry>>,
    relief: Arc<Relief>,
}

impl StandIn {
    pub(crate) fn feed(&self) -> &Feed {
        &self.feed
    }

    pub(crate) fn says(&self, why: &str) {
        self.feed.work_through(source(why));
    }

    pub(crate) fn steps_aside(&self, better: Source) {
        self.relief.turns(Shift::StandsAside);
        self.feed.work_through(better);
    }

    pub(crate) fn steps_in(&self) {
        self.relief.turns(Shift::Works);
    }

    pub(crate) fn is_relieved_by(
        &self,
        better: Source,
        carry: impl FnMut(Act, &Feed) -> Result<(), DeviceError> + Send + 'static,
    ) {
        let mut way = self.way.lock().unwrap_or_else(PoisonError::into_inner);
        self.relief.turns(Shift::IsOver);
        *way = Box::new(carry);
        self.feed.work_through(better);
    }
}

pub fn polled(device: Shared, model: &str, why: &str) -> Live {
    standing_in(device, model, why).0
}

pub(crate) fn standing_in(device: Shared, model: &str, why: &str) -> (Live, StandIn) {
    let relief = Arc::<Relief>::default();
    let mut carrier = Carrier {
        device: Arc::clone(&device),
        relief: Arc::clone(&relief),
        pressed: None,
    };
    let way: Arc<Mutex<Carry>> = Arc::new(Mutex::new(Box::new(move |act, feed| {
        carrier.carry(act)?;
        carrier.look_again(feed);
        Ok(())
    })));
    let carrying = Arc::clone(&way);
    let (live, feed) = Live::open(model, source(why), move |act, feed| {
        let mut way = carrying.lock().unwrap_or_else(PoisonError::into_inner);
        way(act, feed)
    });
    let (watched, until) = (feed.clone(), Arc::clone(&relief));
    let watching = thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(move || watch(&device, &watched, &until));
    if let Err(error) = watching {
        tracing::error!(%error, "the screenshots have no thread");
    }
    (live, StandIn { feed, way, relief })
}

fn source(why: &str) -> Source {
    let grip = Grip {
        fingers: 1,
        types: true,
        buttons: vec![Button::Home, Button::Back],
        ..Grip::default()
    };
    Source::instead(NAME, why, grip)
}

fn locked(device: &Shared) -> MutexGuard<'_, Box<dyn Device>> {
    device.lock().unwrap_or_else(PoisonError::into_inner)
}

fn watch(device: &Shared, feed: &Feed, relief: &Relief) {
    let mut wish = feed.wish();
    let mut last: Option<Arc<Frame>> = None;
    let mut resting = true;
    let mut failures = 0;
    while !wish.closed {
        let shift = *relief.shift();
        if shift == Shift::IsOver {
            return;
        }
        let pause = match (shift, wish.pace) {
            (Shift::Works, Pace::Full) => FULL,
            (Shift::Works, Pace::Low) => LOW,
            _ => {
                if shift == Shift::StandsAside {
                    (last, failures) = (None, 0);
                }
                if !resting {
                    locked(device).rest();
                    resting = true;
                }
                wish = feed.rest_beside(&relief.bell, wish, ASLEEP);
                continue;
            }
        };
        resting = false;
        let taken = {
            let mut device = locked(device);
            if feed.is_over() {
                return;
            }
            let taken = device.frame();
            taken.map_err(|error| (device.why_lost(&error), error))
        };
        match taken {
            Ok(Some(frame)) => {
                failures = 0;
                show(frame, &mut last, feed, relief);
            }
            Ok(None) => failures = 0,
            Err((why, error)) => {
                failures += 1;
                let shift = relief.shift();
                if failures == PATIENCE && *shift == Shift::Works {
                    tracing::warn!(%error, "the pictures of a device stopped");
                    feed.say(State::Lost {
                        why: why.to_owned(),
                        retrying: true,
                    });
                }
            }
        }
        wish = feed.rest_beside(&relief.bell, wish, pause);
    }
}

fn show(frame: Frame, last: &mut Option<Arc<Frame>>, feed: &Feed, relief: &Relief) {
    let shift = relief.shift();
    if *shift != Shift::Works {
        return;
    }
    if last.as_deref() == Some(&frame) {
        feed.say(State::Live);
        return;
    }
    let frame = Arc::new(frame);
    match Picture::encoded(Arc::clone(&frame)) {
        Ok(picture) => {
            *last = Some(frame);
            feed.show(picture);
        }
        Err(error) => tracing::debug!(%error, "a screenshot could not be read"),
    }
}

struct Carrier {
    device: Shared,
    relief: Arc<Relief>,
    pressed: Option<Place>,
}

impl Carrier {
    fn carry(&mut self, act: Act) -> Result<(), DeviceError> {
        match act {
            Act::Touch(touch) => self.touch(touch),
            Act::Text(text) => locked(&self.device).type_text(&text, None),
            Act::Press(press) => match plain_key(press) {
                Some(key) => locked(&self.device).key(key),
                None => Ok(()),
            },
            Act::Button(Button::Home) => locked(&self.device).key(device::Key::Home),
            Act::Button(Button::Back) => locked(&self.device).key(device::Key::Back),
            Act::Button(_) | Act::Hover(_) | Act::Wheel(_) | Act::Turn(_) => Ok(()),
        }
    }

    fn touch(&mut self, touch: Touch) -> Result<(), DeviceError> {
        match touch.phase {
            Phase::Down => self.pressed = Some(touch.first),
            Phase::Move => {}
            Phase::Cancel => self.pressed = None,
            Phase::Up => {
                let Some(from) = self.pressed.take() else {
                    return Ok(());
                };
                let to = touch.first;
                let mut device = locked(&self.device);
                let size = device.touch_size()?;
                if (to.x - from.x).abs() < STILL && (to.y - from.y).abs() < STILL {
                    let (x, y) = from.on(size);
                    return device.tap(&Target::Point { x, y });
                }
                return device.swipe(from.on(size), to.on(size));
            }
        }
        Ok(())
    }

    fn look_again(&self, feed: &Feed) {
        let is_working = *self.relief.shift() == Shift::Works;
        if !is_working
            || self.pressed.is_some()
            || feed.is_over()
            || feed.wish().pace == Pace::Paused
        {
            return;
        }
        let taken = locked(&self.device).frame();
        if let Ok(Some(frame)) = taken {
            show(frame, &mut None, feed, &self.relief);
        }
    }
}

fn plain_key(press: Press) -> Option<device::Key> {
    match press.key {
        Key::Enter => Some(device::Key::Enter),
        Key::Tab => Some(device::Key::Tab),
        Key::Escape => Some(device::Key::Escape),
        Key::Backspace => Some(device::Key::Backspace),
        _ => None,
    }
}
