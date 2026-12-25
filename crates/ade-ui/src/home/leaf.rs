use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Pixels, div, relative};

use crate::theme::layout;
use crate::tokens::{DIM_ALPHA, home, leaf, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leaf {
    Annotated,
    Plain,
}

impl Leaf {
    pub(crate) fn of(center: Pixels) -> Self {
        if center >= leaf::ANNOTATED {
            Leaf::Annotated
        } else {
            Leaf::Plain
        }
    }

    pub(crate) fn annotated(self) -> bool {
        self == Leaf::Annotated
    }

    pub(crate) fn column(self) -> Div {
        v_flex()
            .w_full()
            .max_w(leaf::PAGE)
            .mx_auto()
            .px(space::S8)
            .pt(leaf::TOP)
            .pb(space::S12)
    }

    pub(crate) fn row(self, notes: Option<Div>, body: impl IntoElement) -> Div {
        match self {
            Leaf::Plain => div().w_full().child(body),
            Leaf::Annotated => h_flex()
                .w_full()
                .items_start()
                .gap(leaf::GAP)
                .child(
                    v_flex()
                        .flex_none()
                        .w(leaf::MARGIN)
                        .items_end()
                        .children(notes),
                )
                .child(div().flex_1().min_w_0().child(body)),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Columns {
    pub(super) leaf: Leaf,
    pub(super) side: Pixels,
    pub(super) text: Pixels,
    pub(super) title: Pixels,
}

impl Columns {
    pub(super) fn of(center: Pixels) -> Self {
        let beside = (center - leaf::PAGE.px()).max(Pixels::ZERO) / 2.;
        let side = space::S8 + (space::S2 - beside).max(Pixels::ZERO);
        let text = center.min(leaf::PAGE.px()) - side * 2.;
        Self {
            leaf: Leaf::of(center),
            side,
            text,
            title: (text - home::AGE - space::S4) * home::TITLE_SHARE,
        }
    }
}

pub(crate) fn progress_rule(done: Option<f32>, live: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let lit = if live {
        theme.ring
    } else {
        theme.muted_foreground.opacity(DIM_ALPHA)
    };
    div()
        .relative()
        .w_full()
        .h(layout::HAIRLINE)
        .bg(theme.border)
        .children(done.map(|done| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(relative(done.clamp(0.0, 1.0)))
                .bg(lit)
        }))
}
