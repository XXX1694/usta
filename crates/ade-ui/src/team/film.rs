use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ade_core::{Picture, Reel, Team};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Context, Div, Pixels, div};

use super::TeamView;
use super::scale::Scale;
use super::view::View;
use super::words::{BACK_TO_NOW, REPLAY};
use crate::ids;
use crate::motion::{Edge, opened};
use crate::tokens::motion::OPENS;
use crate::tokens::{Type, space};

const PLAY: &str = "Play";
const PAUSE: &str = "Pause";
const SLOWER: u32 = 2;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Line {
    from: f32,
    since: Option<Instant>,
}

impl Line {
    pub(super) fn leaves(from: f32, at: Instant) -> Self {
        Self {
            from,
            since: Some(at),
        }
    }

    pub(super) fn towards(self, to: f32, at: Instant) -> f32 {
        let passed = self.since.map(|since| at.saturating_duration_since(since));
        passed.map_or(to, |passed| {
            self.from + (to - self.from) * opened(passed / SLOWER)
        })
    }

    pub(super) fn words(self, at: Instant) -> f32 {
        let passed = self.since.map(|since| at.saturating_duration_since(since));
        passed.map_or(1.0, |passed| Edge::opening(passed).words)
    }

    pub(super) fn rests(self) -> Option<Instant> {
        self.since.map(|since| since + OPENS * SLOWER)
    }

    pub(super) fn moves(self, at: Instant) -> bool {
        self.rests().is_some_and(|rests| at < rests)
    }
}

pub(super) struct Film {
    pub(super) reel: Reel,
    pub(super) whole: Option<Rc<Picture>>,
    pub(super) comes_back_to: View,
    stands: Duration,
    plays: Option<Instant>,
    pub(super) track: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Film {
    pub(super) fn of(team: &Team, comes_back_to: View) -> Self {
        let reel = Reel::of(team);
        let whole = reel.picture(reel.length()).map(Rc::new);
        Self {
            reel,
            whole,
            comes_back_to,
            stands: Duration::ZERO,
            plays: None,
            track: Rc::default(),
        }
    }

    pub(super) fn plays(&self) -> bool {
        self.plays.is_some()
    }

    pub(super) fn from(&self) -> Duration {
        self.stands
    }

    pub(super) fn at(&self, now: Instant) -> Duration {
        let passed = self
            .plays
            .map_or(Duration::ZERO, |since| now.saturating_duration_since(since));
        (self.stands + passed).min(self.reel.length())
    }

    pub(super) fn share_of_the_whole(&self, now: Instant) -> f32 {
        let at = self.reel.time_at(self.at(now));
        let ends = self.reel.time_at(self.reel.length());
        let whole = self.whole.as_ref();
        let share = whole
            .zip(at)
            .zip(ends)
            .map(|((whole, at), ends)| Scale::between(whole.began, ends).share(at));
        share.unwrap_or(1.0)
    }

    pub(super) fn picture_at(&self, share: f32) -> Option<Picture> {
        let ends = self.reel.time_at(self.reel.length())?;
        let scale = Scale::between(self.whole.as_ref()?.began, ends);
        self.reel.picture(self.reel.film_at(scale.at(share)))
    }

    pub(super) fn is_over(&self, now: Instant) -> bool {
        self.at(now) >= self.reel.length()
    }

    pub(super) fn play(&mut self, now: Instant) {
        if self.is_over(now) {
            self.stands = Duration::ZERO;
        }
        self.plays = Some(now);
    }

    pub(super) fn stand(&mut self, now: Instant) {
        self.stands = self.at(now);
        self.plays = None;
    }

    pub(super) fn seek(&mut self, to: Duration) {
        self.stands = to.min(self.reel.length());
        self.plays = None;
    }

    pub(super) fn step(&mut self, forward: bool, now: Instant) {
        let at = self.at(now);
        let to = match forward {
            true => self.reel.next_stop(at).unwrap_or(self.reel.length()),
            false => self.reel.stop_before(at).unwrap_or_default(),
        };
        self.seek(to);
    }

    fn share_at(&self, x: Pixels) -> Option<f32> {
        let track = self.track.get()?;
        let share = (x - track.left()) / track.size.width.max(Pixels::from(1.));
        Some(share.clamp(0.0, 1.0))
    }
}

impl TeamView {
    pub(super) fn seek_to(&mut self, x: Pixels, scale: Scale, cx: &mut Context<Self>) {
        if let Some(film) = &mut self.film
            && let Some(share) = film.share_at(x)
        {
            film.seek(film.reel.film_at(scale.at(share)));
            self.line = Line::default();
            self.stepping = None;
            cx.notify();
        }
    }

    pub(super) fn film_keys(&self, cx: &Context<Self>) -> Option<Div> {
        self.film.as_ref()?;
        let (icon, word) = match self.film_goes_on() {
            true => (IconName::Pause, PAUSE),
            false => (IconName::Play, PLAY),
        };
        let keys = h_flex()
            .flex_none()
            .gap(space::S1)
            .child(
                div()
                    .type_meta()
                    .font_medium()
                    .text_color(cx.theme().muted_foreground)
                    .child(REPLAY),
            )
            .child(
                Button::new(ids::TEAM_FILM_PLAY)
                    .ghost()
                    .icon(icon)
                    .tooltip(word)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_film(cx))),
            )
            .child(
                Button::new(ids::TEAM_FILM_CLOSE)
                    .ghost()
                    .icon(IconName::X)
                    .tooltip(BACK_TO_NOW)
                    .on_click(cx.listener(|this, _, _, cx| this.close_film(cx))),
            );
        Some(keys)
    }
}
