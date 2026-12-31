mod face;
mod hold;
mod speech;
mod spot;

use std::sync::Arc;

use ade_voice::{Going, Hearing};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, Entity, Global, Subscription, Task, WeakEntity, Window};

pub(crate) use face::{Spoken, is_the_key, key_down, mic, said_at, strip};
pub use speech::Speech;
pub(crate) use spot::{Spot, Stays, joined, while_it_is};

use crate::cockpit::Cockpit;

struct Shared(Entity<Voice>);

impl Global for Shared {}

pub struct Voice {
    cockpit: WeakEntity<Cockpit>,
    speech: Option<Arc<dyn Speech>>,
    spot: Option<Spot>,
    next: Option<Spot>,
    phase: Phase,
    held: bool,
    wave: u64,
    going: Option<Arc<Going>>,
    hearing: Option<Hearing>,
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
            held: false,
            wave: 0,
            going: None,
            hearing: None,
            work: None,
            tells: None,
            leaves: None,
        }
    }

    fn phase_at(&self, place: &ElementId) -> Phase {
        match &self.spot {
            Some(spot) if spot.place() == place => self.phase,
            _ => Phase::Idle,
        }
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

pub(crate) fn begins(spot: &Spot, window: &mut Window, cx: &mut App) {
    if let Some(voice) = shared(cx) {
        voice.update(cx, |voice, cx| voice.down(spot.clone(), window, cx));
    }
}

pub(crate) fn ends(window: &mut Window, cx: &mut App) {
    if let Some(voice) = shared(cx) {
        voice.update(cx, |voice, cx| voice.up(window, cx));
    }
}

fn is_cancelled(window: &mut Window, cx: &mut App) {
    if let Some(voice) = shared(cx) {
        voice.update(cx, |voice, cx| voice.cancel(window, cx));
    }
}
