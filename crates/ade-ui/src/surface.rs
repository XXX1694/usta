use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Stateful, TestSupportExt, Window};

use crate::fill;
use crate::motion::hover_fill;
use crate::theme::layout;
use crate::tokens::{radius, size, space, toc};
use crate::widgets::waiting_border;

pub trait Card: Styled + Sized {
    fn card(self, cx: &App) -> Self {
        self.p(space::CARD)
            .rounded(radius::LG)
            .border_1()
            .border_color(fill::card(cx))
            .bg(fill::card(cx))
    }

    fn waiting_card(self, waiting: bool, cx: &App) -> Self {
        asking(self.card(cx), waiting, cx)
    }

    fn slip(self, cx: &App) -> Self {
        self.bg(fill::card(cx)).rounded(radius::LG)
    }
}

impl<T: Styled> Card for T {}

fn asking<T: Styled>(surface: T, waiting: bool, cx: &App) -> T {
    surface.border_color(waiting_border(waiting, cx))
}

pub fn grouped(rows: impl IntoIterator<Item = Stateful<Div>>, waiting: bool, cx: &App) -> Div {
    let line = cx.theme().border;
    let corner = radius::LG - layout::HAIRLINE;
    let rows: Vec<Stateful<Div>> = rows.into_iter().collect();
    let last = rows.len().saturating_sub(1);
    let frame = v_flex()
        .w_full()
        .rounded(radius::LG)
        .border_1()
        .bg(fill::card(cx));
    asking(frame, waiting, cx).children(rows.into_iter().enumerate().map(|(at, row)| {
        row.when(at > 0, |row| row.border_t_1().border_color(line))
            .when(at == 0, |row| row.rounded_t(corner))
            .when(at == last, |row| row.rounded_b(corner))
            .test_support()
    }))
}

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
    pointed_row(id, selected, |_| (), window, cx)
}

pub fn pointed_row(
    id: impl Into<ElementId>,
    selected: bool,
    pointed: impl Fn(&mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let (shown, track) = hover_fill(&id, fill::hover(cx).opacity(toc::HOVERED), window, cx);
    row_frame()
        .id(id)
        .cursor_pointer()
        .bg(if selected { fill::hover(cx) } else { shown })
        .on_hover(move |on, window, cx| {
            track(on, window, cx);
            if *on {
                pointed(cx);
            }
        })
}
