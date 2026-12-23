use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ade_core::{Picture, Reel, Team};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Context, Div, Pixels, SharedString, div};

use super::TeamView;
use super::scale::Scale;
use super::words::{BACK_TO_NOW, REPLAY, since};
use crate::ids;
use crate::tokens::{Type, space};

const PLAY: &str = "Play";
const PAUSE: &str = "Pause";

pub(super) struct Film {
    pub(super) reel: Reel,
    stands: Duration,
    plays: Option<Instant>,
    pub(super) track: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Film {
    pub(super) fn of(team: &Team) -> Self {
        Self {
            reel: Reel::of(team),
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
            self.stepping = None;
            cx.notify();
        }
    }

    pub(super) fn film_keys(&self, picture: &Picture, cx: &Context<Self>) -> Option<Div> {
        let film = self.film.as_ref()?;
        let theme = cx.theme();
        let ended = film.reel.time_at(film.reel.length())?;
        let told = format!(
            "{} of {}",
            since(picture, picture.at),
            since(picture, ended)
        );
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
                    .text_color(theme.foreground)
                    .child(REPLAY),
            )
            .child(
                div()
                    .type_note()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(told)),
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
