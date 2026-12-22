use std::time::Duration;

use ade_board::{DifferenceIs, LaneIs, RunState};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Hsla, Role, SharedString, TestSupportExt, Window, div};

use super::lanes::{sideways, sign};
use super::measure::Grid;
use super::page::BoardPage;
use super::variants::capital;
use super::words::{Cell, Sign, Tone, cell, cell_says, seconds, told_apart, tone};
use crate::focus::Keyboard as _;
use crate::glass::flat;
use crate::tokens::{Type, board, radius, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

const FAILED: &str = "Failed";
const DIFFERS: &str = "Differs";
const NOT_REACHED: &str = "–";

const AT_ONCE: Duration = Duration::from_millis(50);

fn note_of(run: &RunState, step: usize) -> Option<String> {
    let failed = run.lanes.iter().find_map(|lane| match &lane.state {
        LaneIs::Failed {
            step: Some(at),
            why,
        } if *at == step => Some(capital(why)),
        _ => None,
    });
    failed.or_else(|| told_apart(run, step).next().map(|it| it.words.clone()))
}

fn marked(run: &RunState, step: usize, lane: usize, cx: &Context<BoardPage>) -> AnyElement {
    let theme = cx.theme();
    let known = cell(run, lane, step);
    let says: SharedString = cell_says(run, lane, step).into();
    let worded = |icon: IconName, word: &'static str, ink: Hsla| {
        h_flex()
            .gap(space::S1)
            .type_note()
            .font_medium()
            .text_color(ink)
            .child(inline_icon(icon).text_color(ink))
            .child(word)
            .into_any_element()
    };
    let mark = match known {
        Cell::Ahead => None,
        Cell::Now => Some(sign(Sign::Works, ids::board_cell(step, lane), cx)),
        Cell::Passed => Some(
            inline_icon(IconName::Check)
                .text_color(fill::idle(cx))
                .into_any_element(),
        ),
        Cell::NotCompared => Some(
            inline_icon(IconName::CircleDashed)
                .text_color(fill::idle(cx))
                .into_any_element(),
        ),
        Cell::NotReached => Some(
            div()
                .type_note()
                .text_color(fill::idle(cx))
                .child(NOT_REACHED)
                .into_any_element(),
        ),
        Cell::Failed => Some(worded(IconName::X, FAILED, theme.danger)),
        Cell::Differs => Some(worded(IconName::EqualNot, DIFFERS, theme.foreground)),
    };
    let said = says.clone();
    h_flex()
        .id(ids::board_cell(step, lane))
        .w_full()
        .h(size::META_LINE)
        .role(Role::Cell)
        .aria_label(says)
        .children(mark)
        .when(known != Cell::Ahead, |cell| {
            cell.tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
        })
        .test_support()
        .into_any_element()
}

fn detail(
    page: &BoardPage,
    run: &RunState,
    step: usize,
    grid: Grid,
    cx: &Context<BoardPage>,
) -> AnyElement {
    let quiet = cx.theme().muted_foreground;
    let said = note_of(run, step);
    let told = told_apart(run, step).filter(|it| it.is != DifferenceIs::Result);
    let told = told.map(|it| it.words.clone());
    let told: Vec<String> = told.filter(|it| Some(it) != said.as_ref()).collect();
    let cells: Vec<AnyElement> = run
        .lanes
        .iter()
        .enumerate()
        .map(|(at, lane)| {
            let known = lane.steps.get(step).cloned().unwrap_or_default();
            let seen = known.seen.map(|seen| {
                let parts = [seen.name, seen.value];
                let parts: Vec<String> = parts.into_iter().filter(|it| !it.is_empty()).collect();
                parts.join(": ")
            });
            let failed_here = cell(run, at, step) == Cell::Failed;
            let film = page.films.get(&at).filter(|_| failed_here);
            let still = film.and_then(|film| film.read(cx).still());
            v_flex()
                .w_full()
                .gap(space::S1)
                .type_note()
                .text_color(quiet)
                .children(still.map(|(print, size)| {
                    let still = flat(&lane.platform, Some(size), Some(print), cx);
                    div()
                        .id(ids::board_still(step, at))
                        .w_full()
                        .h(grid.screen)
                        .child(still)
                        .test_support()
                }))
                .children(seen.filter(|seen| !seen.is_empty()).map(|seen| {
                    div()
                        .line_clamp(3)
                        .text_ellipsis()
                        .text_color(fill::soft(cx))
                        .child(SharedString::from(seen))
                }))
                .children(
                    known
                        .took
                        .filter(|took| *took >= AT_ONCE)
                        .map(|took| SharedString::from(seconds(took))),
                )
                .into_any_element()
        })
        .collect();
    h_flex()
        .id(ids::board_step_detail(step))
        .w_full()
        .items_start()
        .gap(board::GAP)
        .pt(space::S1)
        .pb(space::S4)
        .child(
            v_flex()
                .flex_none()
                .w(grid.steps)
                .pl(board::NUMBER + space::S3)
                .gap(space::S1)
                .type_note()
                .text_color(quiet)
                .children(told.into_iter().map(SharedString::from)),
        )
        .child(sideways(page, &format!("detail-{step}"), grid, cells, cx))
        .test_support()
        .into_any_element()
}

pub(super) fn rows(
    page: &BoardPage,
    run: &RunState,
    grid: Grid,
    window: &Window,
    cx: &Context<BoardPage>,
) -> Vec<AnyElement> {
    let theme = cx.theme();
    let (bright, quiet, line) = (theme.foreground, theme.muted_foreground, theme.border);
    let hover = fill::hover(cx);
    run.steps
        .iter()
        .enumerate()
        .map(|(step, words)| {
            let tone = tone(run, step);
            let ink = match tone {
                Tone::Ahead => fill::idle(cx),
                Tone::Quiet => quiet,
                Tone::Loud => bright,
            };
            let open = page.chosen == Some(step);
            let note = note_of(run, step).filter(|_| tone == Tone::Loud);
            let named = match &note {
                Some(note) => format!("Step {}, {words}. {note}", step + 1),
                None => format!("Step {}, {words}", step + 1),
            };
            let said = v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .type_meta()
                        .text_color(ink)
                        .when(tone == Tone::Loud, |words| words.font_medium())
                        .child(SharedString::from(words.clone())),
                )
                .children(note.map(|note| {
                    div()
                        .type_note()
                        .text_color(quiet)
                        .when(!open, |note| note.line_clamp(2).text_ellipsis())
                        .child(SharedString::from(note))
                }));
            let cells: Vec<AnyElement> = (0..run.lanes.len())
                .map(|lane| marked(run, step, lane, cx))
                .collect();
            let row = h_flex()
                .id(ids::board_step(step))
                .relative()
                .mx(-space::S3)
                .px(space::S3)
                .rounded(radius::MD)
                .min_h(size::ROW_LG)
                .py(space::S2)
                .items_start()
                .gap(board::GAP)
                .cursor_pointer()
                .role(Role::Button)
                .aria_label(named)
                .aria_expanded(open)
                .hover(move |row| row.bg(hover))
                .keyboard_ring(cx)
                .kept_by_keyboard()
                .on_click(cx.listener(move |this, _, _, cx| this.choose(step, cx)))
                .child(
                    h_flex()
                        .flex_none()
                        .w(grid.steps)
                        .items_start()
                        .gap(space::S3)
                        .child(
                            div()
                                .flex_none()
                                .w(board::NUMBER)
                                .text_right()
                                .type_note()
                                .text_color(if tone == Tone::Loud {
                                    quiet
                                } else {
                                    fill::idle(cx)
                                })
                                .child(SharedString::from((step + 1).to_string())),
                        )
                        .child(said),
                )
                .child(sideways(page, &step.to_string(), grid, cells, cx));
            let near = page.walk.is_here(step) && page.walk.is_focused(window);
            let row = row.when(near, |row| row.child(page.walk.sight_in(&page.scroll)));
            v_flex()
                .w_full()
                .border_b_1()
                .border_color(line)
                .child(page.walk.stop(step, row.test_support()))
                .when(open, |row| row.child(detail(page, run, step, grid, cx)))
                .into_any_element()
        })
        .collect()
}
