use std::sync::Arc;

use ade_board::{Archived, RunIs, RunState};
use ade_core::time;
use chrono::{Local, NaiveDate, NaiveDateTime};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Role, SharedString, Stateful, TestSupportExt, div,
};

use super::evidence::beside;
use super::measure::Grid;
use super::opening::open_run;
use super::page::BoardPage;
use super::words::{begun_at, headline, result, when};
use crate::cockpit::Cockpit;
use crate::focus::Keyboard as _;
use crate::tokens::{Type, board, leaf, press, size, space, width};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{fill, ids};

pub(super) const EARLIER: &str = "Earlier runs";
const SHOW_ALL: &str = "Show all";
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
        RunIs::Stopped | RunIs::Going => (IconName::Square, theme.muted_foreground),
    };
    inline_icon(icon).text_color(ink).into_any_element()
}

pub(super) fn row(
    cockpit: &Entity<Cockpit>,
    past: &Archived,
    today: NaiveDate,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let (quiet, hover) = (theme.muted_foreground, fill::hover(cx));
    let line = h_flex()
        .id(ids::board_earlier(&past.id))
        .w_full()
        .min_h(size::ROW_LG)
        .gap(space::S3)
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
                    .child(SharedString::from(why.clone())),
            )
            .child(time(stamped(&past.id))),
    }
}

pub(super) fn others(all: Vec<Arc<Archived>>, shown: Option<&str>) -> Vec<Arc<Archived>> {
    all.into_iter()
        .filter(|past| Some(past.id.as_str()) != shown)
        .collect()
}

pub(super) fn chapter(
    page: &BoardPage,
    run: &RunState,
    grid: Grid,
    cx: &Context<BoardPage>,
) -> Option<AnyElement> {
    let line = cx.theme().border;
    let all = others(page.desk.read(cx).earlier(), Some(&run.id));
    if all.is_empty() {
        return None;
    }
    let today = today();
    let more = all.len() > board::EARLIER && !page.all_earlier;
    let shown = if more { board::EARLIER } else { all.len() };
    let rows = all.iter().take(shown).map(|past| {
        row(&page.cockpit, past, today, cx)
            .border_b_1()
            .border_color(line)
            .test_support()
    });
    let rest = more.then(|| {
        h_flex().ml(-press::PAD).pt(space::S1).child(
            Button::new(ids::BOARD_EARLIER_ALL)
                .label(SHOW_ALL)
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
            .child(beside(EARLIER, grid, cx).pb(space::S1))
            .children(rows)
            .children(rest)
            .into_any_element(),
    )
}
