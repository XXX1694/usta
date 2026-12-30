use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

use ade_core::{AgentKind, SessionId};
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, Global, Hsla, IntoElement, Pixels, Stateful, TestSupportExt, Transformation, Window,
    div, size,
};

use super::{Sign, sign};
use crate::berkut::small_sign;
use crate::motion::{now, progress};
use crate::session_sign::ink_of;
use crate::theme::layout::HAIRLINE;
use crate::tokens::motion::{SIGN_COMES_FROM, TURN};
use crate::tokens::size as sizes;
use crate::widgets::inline_icon;
use crate::{fill, ids};

#[derive(Clone, Copy, Default)]
struct Turned {
    waits: bool,
    since: Option<Instant>,
}

#[derive(Default)]
struct Known(RefCell<HashMap<SessionId, Turned>>);

impl Global for Known {}

impl Known {
    fn sees(&self, session: SessionId, waits: bool, now: Instant) -> Option<Instant> {
        let mut all = self.0.borrow_mut();
        let first = Turned { waits, since: None };
        let turned = all.entry(session).or_insert(first);
        if turned.waits != waits {
            let since = waits.then_some(now);
            *turned = Turned { waits, since };
        }
        turned.since
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct InSight {
    is_ready: bool,
    since: Option<Instant>,
}

impl InSight {
    fn found(is_ready: bool) -> Self {
        let since = None;
        Self { is_ready, since }
    }

    fn sees(&mut self, is_ready: bool, now: Instant) -> Option<Instant> {
        if self.is_ready != is_ready {
            let since = is_ready.then_some(now);
            *self = Self { is_ready, since };
        }
        self.since
    }
}

fn is_ready(sign: Sign, agent: AgentKind) -> bool {
    sign == Sign::Ready && agent != AgentKind::Shell
}

#[derive(IntoElement)]
pub(super) struct Flag {
    pub(super) session: SessionId,
    pub(super) agent: AgentKind,
    pub(super) sign: Sign,
    pub(super) lit: bool,
}

fn rim(share: f32) -> Pixels {
    let whole = sizes::DOT / 2.;
    HAIRLINE + (whole - HAIRLINE) * share
}

fn closing(share: f32, ink: Hsla) -> Div {
    div()
        .flex_none()
        .size(sizes::DOT)
        .rounded_full()
        .border(rim(share))
        .border_color(ink)
}

fn grown(share: f32) -> f32 {
    SIGN_COMES_FROM + (1.0 - SIGN_COMES_FROM) * share
}

fn coming(share: f32, ink: Hsla) -> Stateful<Div> {
    let size = size(grown(share), grown(share));
    let check = inline_icon(IconName::Check)
        .text_color(ink)
        .transform(Transformation::scale(size));
    div().id(ids::SIGN_COMES).opacity(share).child(check)
}

impl RenderOnce for Flag {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let waits = self.sign == Sign::NeedsYou;
        let is_ready = is_ready(self.sign, self.agent);
        let at = now(cx);
        if !cx.has_global::<Known>() {
            cx.set_global(Known::default());
        }
        let waited = cx.global::<Known>().sees(self.session, waits, at);
        let seen = window.use_keyed_state(ids::SIGN_SEEN, cx, |_, _| InSight::found(is_ready));
        let came = seen.update(cx, |seen, _| seen.sees(is_ready, at));
        let since = if waits { waited } else { came };
        let share = progress(true, since, TURN, window, cx);
        match (waits, is_ready, share < 1.0) {
            (true, _, true) => closing(share, fill::waiting(cx)).into_any_element(),
            (_, true, true) => coming(share, cx.theme().foreground)
                .test_support()
                .into_any_element(),
            _ => match self.sign {
                Sign::Works(toil) if self.agent != AgentKind::Shell => {
                    small_sign(toil, ink_of(self.session, cx)).into_any_element()
                }
                _ => sign(self.agent, self.sign, self.lit, cx),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::tokens::ease_out;

    #[test]
    fn only_a_turn_to_waiting_closes_the_circle_and_once() {
        let (known, session) = (Known::default(), SessionId::new());
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        assert_eq!(known.sees(session, false, at(0)), None);
        assert_eq!(known.sees(session, true, at(10)), Some(at(10)));
        assert_eq!(known.sees(session, true, at(500)), Some(at(10)));
        assert_eq!(known.sees(session, false, at(600)), None);
        assert_eq!(known.sees(SessionId::new(), true, at(600)), None);
    }

    #[test]
    fn only_a_turn_that_ended_in_sight_brings_its_tick_and_once() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut watched = InSight::found(false);
        assert_eq!(watched.sees(false, at(0)), None);
        assert_eq!(watched.sees(true, at(40)), Some(at(40)));
        assert_eq!(watched.sees(true, at(900)), Some(at(40)), "once");
        assert_eq!(watched.sees(false, at(950)), None, "at work again");
        let mut found = InSight::found(true);
        assert_eq!(found.sees(true, at(40)), None, "it was ready already");
        let claude = AgentKind::Claude;
        assert!(is_ready(Sign::Ready, claude));
        assert!(
            !is_ready(Sign::Ready, AgentKind::Shell),
            "a shell has its own"
        );
        assert!(!is_ready(Sign::Answered, claude));
    }

    #[test]
    fn the_tick_comes_nearly_whole_and_never_from_nothing() {
        assert_eq!(grown(0.), SIGN_COMES_FROM);
        assert!(grown(0.) >= 0.5, "nothing appears out of a point");
        assert_eq!(grown(1.), 1.);
        let all: Vec<f32> = (0..=10).map(|step| grown(step as f32 / 10.)).collect();
        assert!(all.is_sorted());
    }

    #[test]
    fn the_hole_is_nearly_shut_after_117_ms() {
        let hole = |millis: f32| {
            let share = ease_out(millis / TURN.as_millis() as f32);
            f32::from(sizes::DOT / 2. - rim(share))
        };
        assert_eq!(hole(0.), 3.);
        assert!((hole(117.) - 0.4).abs() < 0.05, "{}", hole(117.));
        assert_eq!(hole(240.), 0.);
    }
}
