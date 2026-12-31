mod face;
mod press;
mod speech;
mod spot;
mod written;

use std::sync::Arc;
use std::time::Instant;

use ade_voice::{Going, Lang};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, Entity, Global, Subscription, Task, WeakEntity, Window};

pub(crate) use face::{Spoken, is_left_by_escape, key_down, mic, said_at, strip};
pub use speech::{Listens, Speech};
pub(crate) use spot::{Page, Spot, Stays, page_of_a_line, page_of_a_text, while_it_is};

use self::written::Written;
use crate::cockpit::Cockpit;

struct Shared(Entity<Voice>);

impl Global for Shared {}

pub struct Voice {
    cockpit: WeakEntity<Cockpit>,
    speech: Option<Arc<dyn Speech>>,
    spot: Option<Spot>,
    next: Option<Spot>,
    phase: Phase,
    lang: Option<Lang>,
    is_known: bool,
    fetches: Option<(Lang, u8)>,
    pressed_at: Option<Instant>,
    changed_at: Option<Instant>,
    wave: u64,
    going: Option<Arc<Going>>,
    listening: Option<Box<dyn Listens>>,
    heard: String,
    written: Option<Written>,
    work: Option<Task<()>>,
    tells: Option<Task<()>>,
    leaves: Option<Subscription>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Downloading,
    Opening,
    Listening,
    Working,
    Reason(Reason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    NoNetwork,
    NoMicrophone,
    NoPermission,
    Unavailable,
    Damaged,
    Failed,
    Cancelled,
    Nothing,
}

impl Phase {
    fn is_at_work(self) -> bool {
        matches!(self, Phase::Opening | Phase::Listening | Phase::Working)
    }
}

impl Reason {
    fn words(self) -> &'static str {
        match self {
            Reason::NoNetwork => say::voice::no_network(),
            Reason::NoMicrophone => say::voice::no_microphone(),
            Reason::NoPermission => say::voice::no_permission(),
            Reason::Unavailable => say::voice::unavailable(),
            Reason::Damaged => say::voice::damaged(),
            Reason::Failed => say::voice::failed(),
            Reason::Cancelled => say::voice::download_stopped(),
            Reason::Nothing => say::voice::heard_nothing(),
        }
    }
}

impl Voice {
    fn new(cockpit: WeakEntity<Cockpit>) -> Self {
        Self {
            cockpit,
            speech: None,
            spot: None,
            next: None,
            phase: Phase::Idle,
            lang: None,
            is_known: false,
            fetches: None,
            pressed_at: None,
            changed_at: None,
            wave: 0,
            going: None,
            listening: None,
            heard: String::new(),
            written: None,
            work: None,
            tells: None,
            leaves: None,
        }
    }

    fn is_at(&self, place: &ElementId) -> bool {
        self.spot.as_ref().is_some_and(|spot| spot.place() == place)
    }

    fn percent(&self) -> u8 {
        self.going.as_ref().map_or(0, |going| going.percent())
    }
}

pub(crate) fn belongs_to(cockpit: &Entity<Cockpit>, cx: &mut App) {
    let cockpit = cockpit.downgrade();
    match shared(cx) {
        Some(voice) => voice.update(cx, |voice, _| voice.cockpit = cockpit),
        None => {
            let voice = cx.new(|_| Voice::new(cockpit));
            cx.set_global(Shared(voice));
        }
    }
}

pub fn hears_with(speech: Arc<dyn Speech>, cx: &mut App) {
    if let Some(voice) = shared(cx) {
        voice.update(cx, |voice, _| voice.speech = Some(speech));
    }
}

fn shared(cx: &App) -> Option<Entity<Voice>> {
    cx.try_global::<Shared>().map(|shared| shared.0.clone())
}

pub(crate) fn is_pressed(spot: &Spot, window: &mut Window, cx: &mut App) {
    let spot = spot.clone();
    window.defer(cx, move |window, cx| {
        if let Some(voice) = shared(cx) {
            voice.update(cx, |voice, cx| voice.pressed(spot, window, cx));
        }
    });
}

pub(crate) fn is_ended_from_anywhere(window: &mut Window, cx: &mut App) -> bool {
    let Some(voice) = shared(cx) else {
        return false;
    };
    let spot = {
        let voice = voice.read(cx);
        let is_on = voice.phase.is_at_work() || voice.phase == Phase::Downloading;
        voice.spot.clone().filter(|_| is_on)
    };
    if let Some(spot) = &spot {
        is_pressed(spot, window, cx);
    }
    spot.is_some()
}

fn is_ended(window: &mut Window, cx: &mut App) {
    if let Some(voice) = shared(cx) {
        voice.update(cx, |voice, cx| voice.ends(window, cx));
    }
}

fn is_cancelled(window: &mut Window, cx: &mut App) {
    if let Some(voice) = shared(cx) {
        voice.update(cx, |voice, cx| voice.cancels(window, cx));
    }
}
