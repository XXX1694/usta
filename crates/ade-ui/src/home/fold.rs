use gpui_kit::{App, Entity, Window};

use crate::cockpit::HomeKey;
use crate::ids;

const QUEUE: &str = "queue";
const NIGHT: &str = "night";
const ROUTINES: &str = "routines";
const COLLISIONS: &str = "collisions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Fold {
    Section(HomeKey),
    Queue,
    Night,
    Routines,
    Collisions,
}

impl Fold {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Section(key) => key.name(),
            Self::Queue => QUEUE,
            Self::Night => NIGHT,
            Self::Routines => ROUTINES,
            Self::Collisions => COLLISIONS,
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Unfolded(Vec<Fold>);

impl Unfolded {
    pub(super) fn kept(window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state(ids::HOME_UNFOLDED, cx, |_, _| Self::default())
    }

    pub(super) fn has(&self, key: Fold) -> bool {
        self.0.contains(&key)
    }

    pub(super) fn opens(&mut self, keys: impl IntoIterator<Item = Fold>) {
        for key in keys {
            if !self.has(key) {
                self.0.push(key);
            }
        }
    }

    pub(super) fn turn(&mut self, key: Fold) {
        match self.0.iter().position(|known| *known == key) {
            Some(at) => {
                self.0.remove(at);
            }
            None => self.0.push(key),
        }
    }
}
