use ade_git::History;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, Hsla, Pixels, SharedString, Stateful, TestSupportExt, div, linear_color_stop,
    linear_gradient,
};

use super::look::Look;
use super::row::{Told as _, arrows};
use super::words;
use crate::focus::Keyboard as _;
use crate::look::ActiveLook as _;
use crate::theme::layout;
use crate::tokens::{Type, commits as token, radius, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

const UP: f32 = 0.;

fn quiet_row(id: &'static str, cx: &App) -> Stateful<Div> {
    let hover = cx.look().glass.plate;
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

fn there(said: String, cx: &App) -> Stateful<Div> {
    div()
        .id(ids::COMMITS_THERE)
        .type_meta()
        .text_color(fill::idle(cx))
        .child(SharedString::from(said))
}

fn what_fits(branch: impl IntoElement, beside: Option<Stateful<Div>>) -> Div {
    let place = || h_flex().h(token::ROW);
    let beside = beside.map(|beside| place().flex_none().child(beside.test_support()));
    h_flex()
        .flex_1()
        .min_w_0()
        .h(token::ROW)
        .flex_wrap()
        .content_start()
        .justify_between()
        .gap_x(space::S2)
        .overflow_hidden()
        .child(place().min_w_0().child(branch))
        .children(beside)
}

pub(super) fn where_i_am(look: &Look, cx: &App) -> Option<Stateful<Div>> {
    let history = &look.history;
    let name = history.here();
    let called = name.map(|name| words::called(name, look.server));
    let said = SharedString::from(called.or_else(|| history.unborn().map(str::to_owned))?);
    let ink = cx.theme().foreground;
    let branch = div()
        .id(ids::COMMITS_BRANCH)
        .min_w_0()
        .truncate()
        .type_meta()
        .font_medium()
        .text_color(ink)
        .child(said.clone())
        .told_as(Some(words::here(history, look.server)))
        .test_support();
    let quiet = cx.theme().muted_foreground;
    let whole = name.and_then(|name| words::whole_branch(name, history, look.server));
    let spoken = [Some(said.to_string()), whole.clone()];
    let spoken: Vec<String> = spoken.into_iter().flatten().collect();
    let waits = name.and_then(|name| arrows(history, name, quiet));
    let waits = waits.or_else(|| whole.map(|said| there(said, cx)));
    let row = quiet_row(ids::COMMITS_HERE, cx)
        .pl(token::LEAD - size::ICON / 2.)
        .gap(space::S2)
        .aria_label(spoken.join(", "))
        .child(
            Icon::new(IconName::GitBranch)
                .size(size::ICON)
                .flex_none()
                .text_color(ink),
        )
        .child(what_fits(branch, waits));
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
        .type_meta()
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
        .type_meta()
        .text_color(fill::idle(cx))
        .child(said)
}

fn fade(ground: Hsla) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .h(token::FADE)
        .bg(linear_gradient(
            UP,
            linear_color_stop(ground, 0.),
            linear_color_stop(ground.opacity(0.), 1.),
        ))
}

fn cut(cx: &App) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .h(layout::HAIRLINE)
        .bg(cx.look().glass.hair)
}

pub(crate) fn cut_above(cx: &App) -> Div {
    cut(cx).top_0()
}

pub(crate) fn cut_below(cx: &App) -> Div {
    cut(cx).bottom_0()
}

pub(crate) fn fade_below(cx: &App) -> Div {
    fade_into(cx.theme().background)
}

pub(crate) fn fade_into(ground: Hsla) -> Div {
    fade(ground).bottom_0()
}
