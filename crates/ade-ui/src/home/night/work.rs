use ade_core::Outcome;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, Pixels, div, relative};

use super::rung::{Rung, Stands};
use crate::fill;
use crate::look::ActiveLook as _;
use crate::theme::layout;
use crate::tokens::workline as token;

fn disc(side: Pixels, ink: Hsla) -> Div {
    div().flex_none().size(side).rounded_full().bg(ink)
}

fn ring(side: Pixels, ink: Hsla) -> Div {
    let ring = div().flex_none().size(side).rounded_full();
    ring.border(token::EDGE).border_color(ink)
}

fn lane(from: f32, to: f32) -> Div {
    h_flex()
        .absolute()
        .top_0()
        .bottom_0()
        .left(relative(from))
        .w(relative(to - from))
}

fn centred(at: f32, sign: Div, side: Pixels) -> Div {
    lane(at, at).child(sign.ml(-side / 2.))
}

impl Rung {
    fn end_of_the_line(&self, cx: &App) -> Option<(Div, Pixels)> {
        let theme = cx.theme();
        let quiet = theme.muted_foreground;
        Some(match &self.stands {
            Stands::Works => return None,
            Stands::Waits => (disc(token::WAITS, fill::waiting(cx)), token::WAITS),
            Stands::Over(over) => match over.outcome {
                _ if over.is_grave() => (disc(token::SAID, quiet), token::SAID),
                Outcome::Proven => (disc(token::PASSED, theme.success), token::PASSED),
                Outcome::Failed => {
                    let cut = div().flex_none().w(token::FELL_WIDE).h(token::FELL_HIGH);
                    (cut.bg(theme.danger), token::FELL_WIDE)
                }
                Outcome::NotProven => (ring(token::NOT_CHECKED, quiet), token::NOT_CHECKED),
                Outcome::Stopped | Outcome::Skipped | Outcome::WaitsForYou => {
                    (disc(token::SAID, quiet), token::SAID)
                }
            },
        })
    }

    fn commit_under_its_sign(&self, ends: f32, cx: &App) -> Option<Div> {
        let has_fallen = matches!(&self.stands, Stands::Over(it) if it.outcome == Outcome::Failed);
        let sign = match has_fallen {
            true => token::FELL_HIGH,
            false => token::PASSED,
        };
        let cut = div()
            .absolute()
            .top(relative(0.5))
            .left(-token::COMMIT_WIDE / 2.)
            .mt(sign / 2. + token::COMMIT_UNDER)
            .w(token::COMMIT_WIDE)
            .h(token::COMMIT_HIGH)
            .bg(cx.theme().foreground);
        self.has_a_commit.then(|| lane(ends, ends).child(cut))
    }

    pub(super) fn drawn_line(&self, cx: &App) -> Vec<AnyElement> {
        let (Some(first), Some(last)) = (self.runs.first(), self.runs.last()) else {
            return Vec::new();
        };
        let (quiet, edge) = (cx.theme().muted_foreground, cx.look().drawn.edge);
        let ink = match self.stands {
            Stands::Works => cx.theme().ring,
            Stands::Over(_) | Stands::Waits => quiet,
        };
        let thread = div().w_full().h(token::THREAD).bg(edge);
        let thread = lane(first.from, last.to).child(thread);
        let runs = self.runs.iter().map(|run| {
            let goes = div()
                .flex_none()
                .w_full()
                .min_w(token::LEAST_GOES)
                .h(token::GOES)
                .bg(ink);
            lane(run.from, run.to).child(goes)
        });
        let begins = centred(first.from, disc(token::SAID, quiet), token::SAID);
        let waits = matches!(self.stands, Stands::Waits).then(|| {
            let still = div().w_full().h(layout::HAIRLINE).bg(edge);
            lane(last.to, 1.).child(still)
        });
        let ends = self.end_of_the_line(cx);
        let ends = ends.map(|(sign, side)| centred(last.to, sign, side));
        std::iter::once(thread)
            .chain(waits)
            .chain(runs)
            .chain([begins])
            .chain(self.commit_under_its_sign(last.to, cx))
            .chain(ends)
            .map(IntoElement::into_any_element)
            .collect()
    }
}
