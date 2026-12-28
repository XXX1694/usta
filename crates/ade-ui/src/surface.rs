use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Stateful, Window};

use crate::fill;
use crate::motion::hover_fill;
use crate::tokens::{radius, size, space, toc};

pub trait Card: Styled + Sized {
    fn card(self, cx: &App) -> Self {
        self.p(space::CARD)
            .rounded(radius::LG)
            .border_1()
            .border_color(fill::card(cx))
            .bg(fill::card(cx))
    }

    fn slip(self, cx: &App) -> Self {
        self.bg(fill::card(cx)).rounded(radius::LG)
    }
}

impl<T: Styled> Card for T {}

pub fn row_frame() -> Div {
    h_flex()
        .h(size::ROW)
        .px(space::S3)
        .gap(space::S2)
        .rounded(radius::MD)
}

pub fn list_row(
    id: impl Into<ElementId>,
    selected: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    pointed_row(id, selected, |_, _| (), window, cx)
}

pub fn pointed_row(
    id: impl Into<ElementId>,
    selected: bool,
    pointed: impl Fn(bool, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let (shown, track) = hover_fill(&id, fill::hover(cx).opacity(toc::HOVERED), window, cx);
    let pressed = fill::pressed(cx);
    row_frame()
        .id(id)
        .cursor_pointer()
        .bg(if selected { fill::hover(cx) } else { shown })
        .active(move |row| row.bg(pressed))
        .on_hover(move |on, window, cx| {
            track(on, window, cx);
            pointed(*on, cx);
        })
}
