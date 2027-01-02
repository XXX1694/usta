use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, div, relative};

use super::super::leaf::Leaf;
use super::rung::Rung;
use super::scale::Part;
use crate::fill;
use crate::glance::Glance;
use crate::look::ActiveLook as _;
use crate::surface::insets_of_what_waits;
use crate::theme::layout;
use crate::tokens::night;

impl Rung {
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

    pub(super) fn moment(glance: Glance, cx: &App) -> Option<Div> {
        let line = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(relative(glance.at))
            .ml(-layout::HAIRLINE / 2.)
            .w(layout::HAIRLINE)
            .bg(fill::idle(cx))
            .opacity(glance.shown);
        glance.is_seen().then_some(line)
    }

    pub(super) fn scale(&self, glance: Glance, cx: &App) -> Div {
        let column = div()
            .relative()
            .h_full()
            .children(self.ground(cx))
            .children(self.drawn_line(cx))
            .children(Self::moment(glance, cx));
        match self.leaf {
            Leaf::Annotated => column.flex_1(),
            Leaf::Plain => column.flex_none().w(night::SCALE_NARROW),
        }
    }
}
