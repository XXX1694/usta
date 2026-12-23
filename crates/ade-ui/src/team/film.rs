use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ade_core::{Reel, Team, WordKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Role,
    SharedString, TestSupportExt, canvas, div, relative,
};

use super::TeamView;
use super::words::{BACK_TO_NOW, stamp};
use crate::fill;
use crate::ids;
use crate::motion::now;
use crate::theme::{drawn, layout};
use crate::tokens::{Type, size, space, team};

const PLAY: &str = "Play";
const PAUSE: &str = "Pause";
const TRACK: &str = "Moment of the replay";

pub(super) struct Film {
    pub(super) reel: Reel,
    stands: Duration,
    plays: Option<Instant>,
    track: Rc<Cell<Option<Bounds<Pixels>>>>,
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

    fn pointed(&self, x: Pixels) -> Option<Duration> {
        Some(self.reel.length().mul_f32(self.share_at(x)?))
    }
}

fn share(part: Duration, whole: Duration) -> f32 {
    if whole.is_zero() {
        return 0.0;
    }
    (part.as_secs_f32() / whole.as_secs_f32()).clamp(0.0, 1.0)
}

fn stops(film: &Film, cx: &App) -> impl Iterator<Item = Div> {
    let length = film.reel.length();
    let theme = cx.theme();
    let quiet = gpui_kit::rgb(drawn::EDGE).into();
    let (message, asks, fault) = (theme.muted_foreground, fill::waiting(cx), theme.danger);
    film.reel.stops().iter().map(move |stop| {
        let ink = match stop.kind {
            WordKind::Task | WordKind::Report => quiet,
            WordKind::Message => message,
            WordKind::Ask => asks,
            WordKind::Fault => fault,
        };
        div()
            .absolute()
            .left(relative(share(stop.film, length)))
            .top(space::S2 + space::S0_5)
            .w(size::STRIPE)
            .h(space::S2)
            .bg(ink)
    })
}

impl TeamView {
    fn seek_to(&mut self, x: Pixels, cx: &mut Context<Self>) {
        if let Some(film) = &mut self.film
            && let Some(to) = film.pointed(x)
        {
            film.seek(to);
            cx.notify();
        }
    }

    pub(super) fn film_bar(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let film = self.film.as_ref()?;
        let theme = cx.theme();
        let at = film.at(now(cx));
        let whole = film.reel.length();
        let began = film.reel.time_at(Duration::ZERO)?;
        let ended = film.reel.time_at(whole)?;
        let moment = film.reel.time_at(at)?;
        let told = format!("{} / {}", stamp(moment - began), stamp(ended - began));
        let (icon, word) = match film.plays() {
            true => (IconName::Pause, PAUSE),
            false => (IconName::Play, PLAY),
        };
        let measured = Rc::clone(&film.track);
        let track = div()
            .id(ids::TEAM_FILM_TRACK)
            .relative()
            .flex_1()
            .min_w_0()
            .h(team::TRACK)
            .role(Role::Slider)
            .aria_label(TRACK)
            .aria_value(told.clone())
            .child(
                canvas(
                    move |bounds, _, _| measured.set(Some(bounds)),
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(team::TRACK / 2.)
                    .h(layout::HAIRLINE)
                    .bg(theme.border),
            )
            .children(stops(film, cx))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(team::TRACK / 2.)
                    .h(layout::HAIRLINE)
                    .w(relative(share(at, whole)))
                    .bg(theme.ring),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(share(at, whole)))
                    .top(space::S1)
                    .bottom(space::S1)
                    .w(size::STRIPE)
                    .bg(theme.foreground),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, press: &MouseDownEvent, _, cx| {
                    this.seek_to(press.position.x, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, moved: &MouseMoveEvent, _, cx| {
                if moved.dragging() {
                    this.seek_to(moved.position.x, cx);
                }
            }))
            .test_support();
        let bar = h_flex()
            .id(ids::TEAM_FILM)
            .flex_none()
            .w_full()
            .h(size::SUBBAR)
            .gap(space::S3)
            .border_t_1()
            .border_color(theme.border)
            .child(
                Button::new(ids::TEAM_FILM_PLAY)
                    .ghost()
                    .icon(icon)
                    .tooltip(word)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_film(cx))),
            )
            .child(track)
            .child(
                div()
                    .flex_none()
                    .type_note()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(told)),
            )
            .child(
                Button::new(ids::TEAM_FILM_CLOSE)
                    .ghost()
                    .icon(IconName::X)
                    .tooltip(BACK_TO_NOW)
                    .on_click(cx.listener(|this, _, _, cx| this.close_film(cx))),
            )
            .test_support();
        Some(bar)
    }
}
