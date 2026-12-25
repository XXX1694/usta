use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

use ade_core::{AgentKind, SessionId};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Global, Hsla, IntoElement, Pixels, Window, div};

use super::{Sign, sign};
use crate::fill;
use crate::motion::{now, progress};
use crate::theme::layout::HAIRLINE;
use crate::tokens::motion::TURN;
use crate::tokens::size;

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

#[derive(IntoElement)]
pub(super) struct Flag {
    pub(super) session: SessionId,
    pub(super) agent: AgentKind,
    pub(super) sign: Sign,
    pub(super) lit: bool,
}

fn rim(share: f32) -> Pixels {
    let whole = size::DOT / 2.;
    HAIRLINE + (whole - HAIRLINE) * share
}

fn closing(share: f32, ink: Hsla) -> Div {
    div()
        .flex_none()
        .size(size::DOT)
        .rounded_full()
        .border(rim(share))
        .border_color(ink)
}

impl RenderOnce for Flag {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let waits = self.sign == Sign::NeedsYou;
        let at = now(cx);
        if !cx.has_global::<Known>() {
            cx.set_global(Known::default());
        }
        let since = cx.global::<Known>().sees(self.session, waits, at);
        let share = progress(true, since, TURN, window, cx);
        match share < 1.0 {
            true => closing(share, fill::waiting(cx)).into_any_element(),
            false => sign(self.agent, self.sign, self.lit, cx),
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
    fn the_hole_is_nearly_shut_after_117_ms() {
        let hole = |millis: f32| {
            let share = ease_out(millis / TURN.as_millis() as f32);
            f32::from(size::DOT / 2. - rim(share))
        };
        assert_eq!(hole(0.), 3.);
        assert!((hole(117.) - 0.4).abs() < 0.05, "{}", hole(117.));
        assert_eq!(hole(240.), 0.);
    }
}
