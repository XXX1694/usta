use std::time::Instant;

use ade_board::{Pair, Stands};
use gpui_kit::{App, Window};

use crate::motion::{now, opened};
use crate::tokens::before as shape;
use crate::tokens::motion::OPENS;

const EDGES: (f32, f32) = (0.12, 0.88);

pub(super) struct Hem {
    at: f32,
    from: f32,
    since: Option<Instant>,
}

impl Default for Hem {
    fn default() -> Self {
        Self {
            at: 1.0,
            from: 1.0,
            since: None,
        }
    }
}

pub(super) fn over_the_change(pair: &Pair) -> f32 {
    let Stands::Changed(places) = &pair.stands else {
        return f32::midpoint(EDGES.0, EDGES.1);
    };
    let size = |rect: &&ade_board::Rect| u64::from(rect.width()) * u64::from(rect.height());
    let largest = places.iter().max_by_key(size);
    let middle = largest.map(|rect| rect.share_of(pair.after.size).center().x);
    middle.unwrap_or_default().clamp(EDGES.0, EDGES.1)
}

impl Hem {
    pub(super) fn rests_at(&self) -> f32 {
        self.at
    }

    fn now(&self, at: Instant) -> f32 {
        let share = self
            .since
            .map_or(1.0, |since| opened(at.saturating_duration_since(since)));
        self.from + (self.at - self.from) * share
    }

    pub(super) fn seen(&mut self, window: &Window, cx: &App) -> f32 {
        let at = now(cx);
        let is_over = self
            .since
            .is_none_or(|since| at.saturating_duration_since(since) >= OPENS);
        if is_over || cx.reduce_motion() {
            self.since = None;
            return self.at;
        }
        window.request_animation_frame();
        self.now(at)
    }

    pub(super) fn sweeps_to(&mut self, share: f32, cx: &App) {
        self.from = 1.0;
        self.at = share;
        self.since = Some(now(cx));
    }

    pub(super) fn goes_to(&mut self, share: f32, cx: &App) {
        self.from = self.now(now(cx));
        self.at = share.clamp(0.0, 1.0);
        self.since = Some(now(cx));
    }

    pub(super) fn is_held_at(&mut self, share: f32) {
        self.at = share.clamp(0.0, 1.0);
        self.since = None;
    }

    pub(super) fn turns_over(&mut self, cx: &App) {
        let to = if self.at > 0.5 { 0.0 } else { 1.0 };
        self.goes_to(to, cx);
    }

    pub(super) fn steps(&mut self, by: f32) {
        self.is_held_at(self.at + by * shape::STEP);
    }
}
