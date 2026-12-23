use ade_git::History;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, Pixels, SharedString, Stateful, TestSupportExt, div, linear_color_stop,
    linear_gradient,
};

use super::row::{Told as _, arrows};
use super::words;
use crate::focus::Keyboard as _;
use crate::tokens::{Type, commits as token, radius, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

const DOWN: f32 = 180.;
const UP: f32 = 0.;

fn quiet_row(id: &'static str, cx: &App) -> Stateful<Div> {
    let hover = fill::hover(cx);
    h_flex()
        .id(id)
        .flex_none()
        .h(token::ROW)
        .mx(space::S2)
        .pr(space::S2)
        .gap(space::S1)
        .rounded(radius::MD)
        .cursor_pointer()
        .keyboard_stop(cx)
        .hover(move |row| row.bg(hover))
}

fn ring(cx: &App) -> Div {
    let ink = cx.theme().foreground;
    let circle = h_flex()
        .size(token::HERE)
        .justify_center()
        .rounded_full()
        .border(token::LINE)
        .border_color(ink)
        .child(div().size(token::DOT).rounded_full().bg(ink));
    h_flex()
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(circle)
}

pub(super) fn where_i_am(history: &History, cx: &App) -> Option<Stateful<Div>> {
    let name = history.here();
    let called = name.map(words::called);
    let said = SharedString::from(called.or_else(|| history.unborn().map(str::to_owned))?);
    let branch = div()
        .id(ids::COMMITS_BRANCH)
        .flex_1()
        .min_w_0()
        .truncate()
        .type_meta()
        .font_medium()
        .text_color(cx.theme().foreground)
        .child(said.clone())
        .told_as(Some(words::here(history)))
        .test_support();
    let row = quiet_row(ids::COMMITS_HERE, cx)
        .pl(token::LEAD - size::ICON / 2.)
        .gap(space::S2)
        .aria_label(said)
        .child(ring(cx))
        .child(branch)
        .children(name.and_then(|name| Some(arrows(history, name, cx)?.test_support())));
    Some(row)
}

pub(super) fn more_branches(history: &History, cx: &App) -> Option<Stateful<Div>> {
    let count = history.folded();
    if count == 0 {
        return None;
    }
    let every = history.shows_every_branch();
    let chevron = match every {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    };
    let said = SharedString::from(words::more_branches(count));
    let row = quiet_row(ids::COMMITS_MORE, cx)
        .aria_label(said.clone())
        .pl(space::S3)
        .type_caption()
        .text_color(cx.theme().muted_foreground)
        .aria_expanded(every)
        .child(said)
        .child(inline_icon(chevron).text_color(fill::idle(cx)));
    Some(row)
}

pub(super) fn the_end(said: &'static str, edge: Pixels, cx: &App) -> Div {
    h_flex()
        .h(token::ROW)
        .pl(edge)
        .type_note()
        .text_color(fill::idle(cx))
        .child(said)
}

fn fade(angle: f32, cx: &App) -> Div {
    let ground = cx.theme().background;
    div()
        .absolute()
        .left_0()
        .right_0()
        .h(token::FADE)
        .bg(linear_gradient(
            angle,
            linear_color_stop(ground, 0.),
            linear_color_stop(ground.opacity(0.), 1.),
        ))
}

pub(crate) fn fade_above(cx: &App) -> Div {
    fade(DOWN, cx).top_0()
}

pub(crate) fn fade_below(cx: &App) -> Div {
    fade(UP, cx).bottom_0()
}
