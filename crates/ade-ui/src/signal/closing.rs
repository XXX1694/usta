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
use crate::motion::{now, progress};
use crate::theme::layout::HAIRLINE;
use crate::tokens::motion::{SIGN_COMES_FROM, TURN};
use crate::tokens::size as sizes;
use crate::widgets::inline_icon;
use crate::{fill, ids};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stands {
    #[default]
    Elsewhere,
    Waiting,
    Ready,
}

impl Stands {
    fn of(sign: Sign, agent: AgentKind) -> Self {
        match sign {
            Sign::NeedsYou => Self::Waiting,
            Sign::Ready if agent != AgentKind::Shell => Self::Ready,
            _ => Self::Elsewhere,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Turned {
    stands: Stands,
    since: Option<Instant>,
}

#[derive(Default)]
struct Known(RefCell<HashMap<SessionId, Turned>>);

impl Global for Known {}

impl Known {
    fn sees(&self, session: SessionId, stands: Stands, now: Instant) -> Option<Instant> {
        let mut all = self.0.borrow_mut();
        let first = Turned {
            stands,
            since: None,
        };
        let turned = all.entry(session).or_insert(first);
        if turned.stands != stands {
            let since = (stands != Stands::Elsewhere).then_some(now);
            *turned = Turned { stands, since };
        }
        turned.since
    }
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
        let stands = Stands::of(self.sign, self.agent);
        let at = now(cx);
        if !cx.has_global::<Known>() {
            cx.set_global(Known::default());
        }
        let since = cx.global::<Known>().sees(self.session, stands, at);
        let share = progress(true, since, TURN, window, cx);
        match (stands, share < 1.0) {
            (Stands::Waiting, true) => closing(share, fill::waiting(cx)).into_any_element(),
            (Stands::Ready, true) => coming(share, cx.theme().foreground)
                .test_support()
                .into_any_element(),
            _ => sign(self.agent, self.sign, self.lit, cx),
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
        let (works, waits) = (Stands::Elsewhere, Stands::Waiting);
        assert_eq!(known.sees(session, works, at(0)), None);
        assert_eq!(known.sees(session, waits, at(10)), Some(at(10)));
        assert_eq!(known.sees(session, waits, at(500)), Some(at(10)));
        assert_eq!(known.sees(session, works, at(600)), None);
        assert_eq!(known.sees(SessionId::new(), waits, at(600)), None);
    }

    #[test]
    fn a_turn_that_ends_brings_its_tick_and_one_found_ready_does_not() {
        let (known, session) = (Known::default(), SessionId::new());
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let claude = AgentKind::Claude;
        let works = Stands::of(Sign::Works(ade_core::Toil::Writes), claude);
        let ready = Stands::of(Sign::Ready, claude);
        assert_eq!(known.sees(session, works, at(0)), None);
        assert_eq!(known.sees(session, ready, at(40)), Some(at(40)));
        assert_eq!(known.sees(session, ready, at(900)), Some(at(40)), "once");
        let found = SessionId::new();
        assert_eq!(
            known.sees(found, ready, at(40)),
            None,
            "it was ready already"
        );
        let shell = Stands::of(Sign::Ready, AgentKind::Shell);
        assert_eq!(shell, Stands::Elsewhere, "a shell keeps its own sign");
        assert_eq!(Stands::of(Sign::Answered, claude), Stands::Elsewhere);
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
