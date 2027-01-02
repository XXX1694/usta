use gpui_kit::component::{ActiveTheme, TitleBar, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, Pixels, TestSupportExt, TitlebarOptions, Window, WindowOptions, div, point,
    transparent_black,
};

use crate::theme::layout;
use crate::tokens::{size, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Ruled,
    Open,
}

pub fn window_options() -> WindowOptions {
    with_the_lights_at(layout::TRAFFIC_LIGHTS)
}

fn with_the_lights_at(inset: Pixels) -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            traffic_light_position: Some(point(inset, inset)),
            ..TitleBar::title_bar_options()
        }),
        ..TitleBar::window_options()
    }
}

pub fn column_head(id: &'static str, rule: Rule, row: Div, cx: &App) -> impl IntoElement + use<> {
    headed(id, rule, row, size::island_head(), cx)
}

pub fn strip_head(id: &'static str, rule: Rule, row: Div, cx: &App) -> impl IntoElement + use<> {
    headed(id, rule, row, size::HEAD, cx)
}

fn headed(
    id: &'static str,
    rule: Rule,
    row: Div,
    height: Pixels,
    cx: &App,
) -> impl IntoElement + use<> {
    let line = match rule {
        Rule::Ruled => cx.theme().border,
        Rule::Open => transparent_black(),
    };
    div()
        .id(id)
        .relative()
        .flex_none()
        .w_full()
        .h(height)
        .child(
            TitleBar::new()
                .window_controls(false)
                .h(height)
                .p_0()
                .bg(transparent_black())
                .border_color(line),
        )
        .child(div().absolute().inset_0().child(row.size_full()))
        .test_support()
}

pub fn row(inset: Pixels) -> Div {
    h_flex().pl(inset).pr(space::S3).gap(space::S2)
}

pub fn edge(cx: &App) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .h(layout::HAIRLINE)
        .bg(cx.theme().border)
}

pub(crate) fn lights_room(window: &Window) -> Pixels {
    if window.is_fullscreen() {
        space::S3
    } else {
        layout::LIGHTS_ROOM
    }
}
