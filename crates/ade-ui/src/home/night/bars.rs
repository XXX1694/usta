use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, div, relative};

use super::super::leaf::Leaf;
use super::super::sheeted::filled_up;
use super::rung::Rung;
use super::scale::Part;
use crate::fill;
use crate::glance::Glance;
use crate::look::ActiveLook as _;
use crate::surface::insets_of_what_waits;
use crate::theme::layout;
use crate::tokens::{night, space};

impl Rung {
    pub(in crate::home) fn beneath(&self, glance: Glance, shown: f32, cx: &App) -> Div {
        let share = |ink: Hsla| ink.opacity(filled_up(ink.a, shown));
        let column = div()
            .relative()
            .children(self.grounds(share, cx))
            .children(Self::moment_in(share, glance, cx));
        let row = h_flex().absolute().inset_0().items_start();
        let row = row.px(space::S2).gap(space::S4);
        let (name, said) = (div().flex_none(), div().flex_none().w(self.said_wide));
        match self.leaf {
            Leaf::Annotated => row
                .child(name.w(self.name_wide))
                .child(column.h(self.row()).flex_1()),
            Leaf::Plain => row
                .child(div().flex_1())
                .child(column.flex_none().h(self.row()).w(night::SCALE_NARROW)),
        }
        .child(said)
    }

    pub(super) fn ground(&self, cx: &App) -> Vec<AnyElement> {
        self.grounds(|ink| ink, cx)
    }

    fn grounds(&self, share: impl Fn(Hsla) -> Hsla, cx: &App) -> Vec<AnyElement> {
        let band = |part: Part| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(part.from))
                .w(relative(part.to - part.from))
                .bg(share(insets_of_what_waits(cx).rest))
                .into_any_element()
        };
        let now = div()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(layout::HAIRLINE)
            .bg(share(cx.look().drawn.edge));
        let limits = self.scale.limits().into_iter().map(band);
        limits.chain([now.into_any_element()]).collect()
    }

    pub(super) fn moment(glance: Glance, cx: &App) -> Option<Div> {
        Self::moment_in(|ink| ink, glance, cx)
    }

    fn moment_in(share: impl Fn(Hsla) -> Hsla, glance: Glance, cx: &App) -> Option<Div> {
        let line = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(relative(glance.at))
            .ml(-layout::HAIRLINE / 2.)
            .w(layout::HAIRLINE)
            .bg(share(fill::idle(cx).opacity(glance.shown)));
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
