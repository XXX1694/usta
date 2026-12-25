use ade_board::{RunIs, RunState};
use ade_core::time;
use ade_words as say;
use chrono::{Local, NaiveDate, NaiveDateTime};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Role, SharedString, Stateful, TestSupportExt, div,
};

use super::desk::Past;
use super::evidence::beside;
use super::measure::Grid;
use super::opening::open_run;
use super::page::BoardPage;
use super::words::{begun_at, headline, result, when};
use crate::cockpit::Cockpit;
use crate::focus::Keyboard as _;
use crate::page::ruled;
use crate::tokens::{Type, board, leaf, press, radius, size, space, width};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{fill, ids};

const STAMP: &str = "%Y%m%d-%H%M";
const STAMP_LENGTH: usize = 13;

fn stamped(id: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(id.get(..STAMP_LENGTH)?, STAMP).ok()
}

pub(super) fn today() -> NaiveDate {
    time::now().with_timezone(&Local).date_naive()
}

fn sign_of(run: &RunState, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let (icon, ink) = match run.is {
        RunIs::Passed => (IconName::Check, theme.success),
        RunIs::Failed => (IconName::X, theme.danger),
        RunIs::Stopped | RunIs::Going => (IconName::CircleStop, theme.muted_foreground),
    };
    inline_icon(icon).text_color(ink).into_any_element()
}

pub(super) fn row(
    cockpit: &Entity<Cockpit>,
    past: &Past,
    today: NaiveDate,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let (quiet, hover) = (theme.muted_foreground, fill::hover(cx));
    let line = h_flex()
        .id(ids::board_earlier(&past.id))
        .min_h(size::ROW_LG)
        .mx(-space::S3)
        .px(space::S3)
        .gap(space::S3)
        .rounded(radius::MD)
        .type_meta();
    let time = |begun: Option<NaiveDateTime>| {
        div()
            .flex_none()
            .w(width::LANE_STATE)
            .text_right()
            .type_note()
            .text_color(quiet)
            .child(SharedString::from(when(begun, today)))
    };
    match &past.run {
        Ok(run) => {
            let (cockpit, id) = (cockpit.clone(), past.id.clone());
            let words = div().flex_1().min_w_0().truncate();
            line.cursor_pointer()
                .role(Role::Button)
                .aria_label(headline(run))
                .hover(move |row| row.bg(hover))
                .keyboard_stop(cx)
                .on_click(move |_, _, cx| open_run(&cockpit, &id, cx))
                .child(sign_of(run, cx))
                .child(
                    words.child(
                        h_flex()
                            .gap(space::S2)
                            .child(SharedString::from(run.scenario.clone()))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(quiet)
                                    .child(SharedString::from(result(run))),
                            ),
                    ),
                )
                .child(time(begun_at(&run.begun)))
        }
        Err(why) => line
            .text_color(fill::idle(cx))
            .child(inline_icon(IconName::FileText).text_color(fill::idle(cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(SharedString::from(say::again(why).into_owned())),
            )
            .child(time(stamped(&past.id))),
    }
}

pub(super) fn entry(past: &Past, row: Stateful<Div>) -> Stateful<Div> {
    v_flex()
        .id(ids::board_earlier_entry(&past.id))
        .child(row.test_support())
}

fn others(all: Vec<Past>, shown: &str) -> Vec<Past> {
    all.into_iter().filter(|past| past.id != shown).collect()
}

pub(super) fn chapter(
    page: &BoardPage,
    run: &RunState,
    grid: Grid,
    cx: &Context<BoardPage>,
) -> Option<AnyElement> {
    let all = others(page.desk.read(cx).earlier(), &run.id);
    if all.is_empty() {
        return None;
    }
    let today = today();
    let more = all.len() > board::EARLIER && !page.all_earlier;
    let shown = if more { board::EARLIER } else { all.len() };
    let rows = all.iter().take(shown);
    let rows = rows.map(|past| entry(past, row(&page.cockpit, past, today, cx)));
    let rest = more.then(|| {
        h_flex().ml(-press::PAD).pt(space::S1).child(
            Button::new(ids::BOARD_EARLIER_ALL)
                .label(say::board::show_all())
                .word(cx.theme().muted_foreground, cx)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.all_earlier = true;
                    cx.notify();
                })),
        )
    });
    Some(
        v_flex()
            .w_full()
            .pt(leaf::SECTION)
            .child(beside(say::board::earlier_runs(), grid, cx).pb(space::S1))
            .child(ruled(rows, cx))
            .children(rest)
            .into_any_element(),
    )
}
