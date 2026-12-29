use ade_core::Outcome;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, div, relative};

use super::super::leaf::Leaf;
use super::rung::{Rung, Stands};
use super::scale::Part;
use crate::closed;
use crate::fill;
use crate::look::ActiveLook as _;
use crate::surface::insets_of_what_waits;
use crate::theme::layout;
use crate::tokens::{night, size, space};
use crate::widgets::dot;

impl Rung {
    fn ink(&self, cx: &App) -> Hsla {
        match &self.stands {
            Stands::Works => cx.theme().ring,
            Stands::Over(over) if over.outcome == Outcome::Proven => cx.theme().foreground,
            Stands::Over(_) | Stands::Waits => fill::idle(cx),
        }
    }

    pub(super) fn ground(&self, cx: &App) -> Vec<AnyElement> {
        let band = |part: Part| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(part.from))
                .w(relative(part.to - part.from))
                .bg(insets_of_what_waits(cx).rest)
                .into_any_element()
        };
        let now = div()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(layout::HAIRLINE)
            .bg(cx.look().drawn.edge);
        let limits = self.scale.limits().into_iter().map(band);
        limits.chain([now.into_any_element()]).collect()
    }

    fn lane(from: f32) -> Div {
        h_flex().absolute().top_0().bottom_0().left(relative(from))
    }

    fn drawn_runs(&self, cx: &App) -> Vec<AnyElement> {
        let ink = self.ink(cx);
        let runs = self.runs.iter().map(|run| {
            let stretch = div()
                .w_full()
                .min_w(night::STRETCH_LEAST)
                .h(night::STRETCH)
                .rounded(night::CORNER)
                .bg(ink);
            Self::lane(run.from)
                .w(relative(run.to - run.from))
                .min_w(night::STRETCH_LEAST)
                .child(stretch)
                .into_any_element()
        });
        let ends = self.runs.last().map(|run| run.to);
        let after = ends.and_then(|ends| self.after(ends, cx));
        runs.chain(after).collect()
    }

    fn after(&self, ends: f32, cx: &App) -> Option<AnyElement> {
        match &self.stands {
            Stands::Waits => {
                let line = div().flex_1().h(layout::HAIRLINE).bg(cx.look().drawn.edge);
                let waits = Self::lane(ends)
                    .right_0()
                    .gap(space::S1)
                    .pr(space::S1)
                    .child(dot(fill::waiting(cx)))
                    .child(line);
                Some(waits.into_any_element())
            }
            Stands::Over(over) if over.outcome == Outcome::Failed => {
                let fell = div().w(size::STRIPE).h(night::FELL).bg(cx.theme().danger);
                let lane = Self::lane(ends).pl(size::STRIPE).child(fell);
                Some(lane.into_any_element())
            }
            _ => None,
        }
    }

    pub(super) fn scale(&self, cx: &App) -> Div {
        let column = div()
            .relative()
            .h_full()
            .children(self.ground(cx))
            .children(match closed::Part::Line.is_open() {
                true => self.drawn_line(cx),
                false => self.drawn_runs(cx),
            });
        match self.leaf {
            Leaf::Annotated => column.flex_1(),
            Leaf::Plain => column.flex_none().w(night::SCALE_NARROW),
        }
    }
}
