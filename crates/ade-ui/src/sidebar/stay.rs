use std::time::{Duration, Instant};

use gpui_kit::Pixels;

use crate::motion::{Edge, opened, turned_at};
use crate::tokens::motion::{LEAVES, OPENS};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stay {
    Stands,
    Comes(Instant),
    Leaves(Instant),
    Moves(Instant),
}

impl Stay {
    pub(super) fn is_over(self, now: Instant) -> bool {
        match self {
            Self::Stands => false,
            Self::Comes(since) => now.saturating_duration_since(since) >= OPENS,
            Self::Leaves(since) => now.saturating_duration_since(since) >= LEAVES,
            Self::Moves(since) => now.saturating_duration_since(since) >= OPENS,
        }
    }

    pub(super) fn is_gone(self) -> bool {
        matches!(self, Self::Leaves(_) | Self::Moves(_))
    }

    pub(crate) fn share(self, now: Instant) -> f32 {
        match self {
            Self::Stands => 1.0,
            Self::Comes(since) => Edge::at(true, Some(since), now).opened,
            Self::Leaves(since) => Edge::at(false, Some(since), now).opened,
            Self::Moves(since) => 1.0 - opened(now.saturating_duration_since(since)),
        }
    }

    pub(super) fn back(self, now: Instant) -> Self {
        match self {
            Self::Leaves(since) => Self::Comes(turned_at(true, Some(since), now)),
            other => other,
        }
    }

    pub(super) fn away(self, now: Instant) -> Self {
        match self {
            Self::Stands => Self::Leaves(now),
            Self::Comes(since) => Self::Leaves(turned_at(false, Some(since), now)),
            leaving => leaving,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Growth {
    pub(super) from: Pixels,
    pub(super) since: Instant,
}

impl Growth {
    pub(crate) fn room(self, to: Pixels, now: Instant) -> Pixels {
        self.from + (to - self.from) * opened(now.saturating_duration_since(self.since))
    }

    pub(super) fn is_over(self, now: Instant) -> bool {
        now.saturating_duration_since(self.since) >= OPENS
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Travel<P> {
    pub(crate) place: P,
    pub(super) from: Pixels,
    pub(super) to: Pixels,
    pub(super) since: Instant,
}

impl<P> Travel<P> {
    pub(crate) fn passed(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.since)
    }

    pub(crate) fn top(&self, now: Instant) -> Pixels {
        self.to + (self.from - self.to) * (1.0 - opened(self.passed(now)))
    }

    pub(crate) fn begins(&self) -> Pixels {
        self.from
    }

    pub(crate) fn ends(&self) -> Pixels {
        self.to
    }

    pub(crate) fn way(&self) -> Pixels {
        (self.from - self.to).abs()
    }
}
