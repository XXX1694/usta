use ade_board::{DifferenceIs, LaneIs, LaneState, RunState};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, TestSupportExt, div};

use super::measure::Grid;
use super::page::BoardPage;
use super::variants::capital;
use crate::folio::above;
use crate::ids;
use crate::tokens::{Type, board, leaf, space};

pub(super) fn beside(title: impl Into<SharedString>, grid: Grid, cx: &Context<BoardPage>) -> Div {
    let quiet = cx.theme().muted_foreground;
    v_flex()
        .flex_none()
        .w(grid.steps)
        .gap(space::S2)
        .child(above(title, quiet))
}

fn failures(
    page: &BoardPage,
    run: &RunState,
    grid: Grid,
    cx: &Context<BoardPage>,
) -> Option<AnyElement> {
    let theme = cx.theme();
    let (quiet, danger) = (theme.muted_foreground, theme.danger);
    let failed = run.lanes.iter().enumerate().filter_map(|(at, lane)| {
        let LaneIs::Failed { step, why } = &lane.state else {
            return None;
        };
        Some((at, lane, *step, why))
    });
    let failed: Vec<_> = failed.collect();
    let (_, _, first, _) = *failed.first()?;
    let place = |step: Option<usize>| match step {
        None => say::board::before_first_step().to_owned(),
        Some(step) => {
            let words = run.steps.get(step).map_or("", String::as_str);
            say::board::step_of(step + 1, words)
        }
    };
    let together = failed.iter().all(|(_, _, step, _)| *step == first);
    let (_, _, _, reason) = *failed.first()?;
    let is_one_reason = together && failed.iter().all(|(_, _, _, why)| *why == reason);
    let name = |lane: &LaneState| {
        div()
            .type_meta()
            .text_color(danger)
            .child(SharedString::from(lane.name.clone()))
    };
    let told = |why: &str| {
        div()
            .type_note()
            .text_color(quiet)
            .child(SharedString::from(capital(why)))
    };
    let alone = failed.len() == 1;
    let columns: Vec<AnyElement> = failed
        .iter()
        .map(|(at, lane, step, why)| {
            v_flex()
                .flex_none()
                .w(board::LANE.end)
                .gap(space::S1)
                .children(page.films.get(at).cloned())
                .when(!alone, |column| column.child(name(lane)))
                .when(!together, |column| {
                    column.child(div().type_note().child(SharedString::from(place(*step))))
                })
                .when(!is_one_reason, |column| column.child(told(why)))
                .into_any_element()
        })
        .collect();
    let words = beside(say::board::what_failed(), grid, cx).when(together, |words| {
        words.child(
            div()
                .type_body()
                .font_medium()
                .child(SharedString::from(place(first))),
        )
    });
    let words = words.when(is_one_reason, |words| words.child(told(reason)));
    let words = words.when(alone, |words| {
        words.children(failed.iter().map(|it| name(it.1)))
    });
    Some(
        h_flex()
            .w_full()
            .items_start()
            .gap(board::GAP)
            .pt(leaf::SECTION)
            .child(words)
            .child(
                h_flex()
                    .id("board-failures")
                    .flex_1()
                    .min_w_0()
                    .items_start()
                    .gap(space::S6)
                    .overflow_x_scroll()
                    .children(columns),
            )
            .into_any_element(),
    )
}

fn differences(run: &RunState, grid: Grid, cx: &Context<BoardPage>) -> Option<AnyElement> {
    let theme = cx.theme();
    let (quiet, line) = (theme.muted_foreground, theme.border);
    let told: Vec<_> = run
        .differences
        .iter()
        .enumerate()
        .filter(|(_, it)| it.is != DifferenceIs::Result)
        .collect();
    if told.is_empty() {
        return None;
    }
    let rows = told.into_iter().map(|(at, it)| {
        let step = run.steps.get(it.step).cloned().unwrap_or_default();
        h_flex()
            .id(ids::board_difference(at))
            .w_full()
            .items_start()
            .gap(board::GAP)
            .py(space::S2)
            .border_b_1()
            .border_color(line)
            .type_meta()
            .child(
                div()
                    .flex_none()
                    .w(grid.steps)
                    .text_color(quiet)
                    .child(SharedString::from(format!("{}  {step}", it.step + 1))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(SharedString::from(it.words.clone())),
            )
            .test_support()
    });
    Some(
        v_flex()
            .w_full()
            .pt(leaf::SECTION)
            .child(beside(say::board::differences(), grid, cx).pb(space::S1))
            .children(rows)
            .into_any_element(),
    )
}

pub(super) fn evidence(
    page: &BoardPage,
    run: &RunState,
    grid: Grid,
    cx: &Context<BoardPage>,
) -> Vec<AnyElement> {
    [failures(page, run, grid, cx), differences(run, grid, cx)]
        .into_iter()
        .flatten()
        .collect()
}
