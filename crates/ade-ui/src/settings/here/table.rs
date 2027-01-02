use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, Stateful, TestSupportExt, div};

use crate::fill;
use crate::ids;
use crate::tokens::scale::Size;
use crate::tokens::{Type, size, space, width};
use crate::week::{PartTold, Told, WeekTold};

const NONE: &str = "·";

pub(super) fn of(told: &Told, cx: &App) -> Div {
    let rows = told.parts.iter().map(|part| row(part, &told.weeks, cx));
    v_flex()
        .w_full()
        .child(head(&told.weeks, cx))
        .children(rows)
}

fn cell() -> Div {
    v_flex()
        .flex_none()
        .w(width::WEEK)
        .items_end()
        .whitespace_nowrap()
        .tabular()
}

fn name() -> Div {
    div().flex_1().min_w(width::FIELD).truncate()
}

fn as_many_weeks_as_fit(line: Size) -> Div {
    h_flex()
        .min_w_0()
        .h(line)
        .flex_wrap()
        .justify_end()
        .overflow_hidden()
        .gap_x(space::S1)
}

fn week_head(week: &WeekTold, is_this_one: bool, cx: &App) -> Stateful<Div> {
    let ink = match is_this_one {
        true => cx.theme().foreground,
        false => cx.theme().muted_foreground,
    };
    cell()
        .id(ids::opened_in_week(week.key.clone()))
        .text_color(ink)
        .aria_label(SharedString::from(format!(
            "{}: {}",
            week.name, week.opened
        )))
        .child(week.date.clone())
}

fn head(weeks: &[WeekTold], cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let this_week = say::week::this_week();
    let cells = weeks
        .iter()
        .map(|week| week_head(week, week.name.as_ref() == this_week, cx).test_support());
    h_flex()
        .w_full()
        .items_end()
        .gap(space::S1)
        .pb(space::S1)
        .border_b_1()
        .border_color(cx.theme().border)
        .type_note()
        .child(name().text_color(quiet).child(say::week::week_starting()))
        .child(as_many_weeks_as_fit(size::META_LINE).children(cells))
}

fn row(part: &PartTold, weeks: &[WeekTold], cx: &App) -> Div {
    let idle = fill::idle(cx);
    let cells = weeks.iter().map(|week| match week.times(part.what) {
        Some(times) => cell().child(SharedString::from(times.to_string())),
        None => cell().text_color(idle).child(NONE),
    });
    h_flex()
        .w_full()
        .h(size::CODE_LINE)
        .mt(space::S1)
        .gap(space::S1)
        .type_meta()
        .child(
            name()
                .text_color(cx.theme().muted_foreground)
                .child(part.name.clone()),
        )
        .child(as_many_weeks_as_fit(size::CODE_LINE).children(cells))
}
