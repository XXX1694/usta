use ade_board::{LaneState, RunIs, RunState};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::InteractiveElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, Pixels, Role, SharedString, Stateful,
    TestSupportExt, div,
};

use super::measure::Grid;
use super::page::{BoardPage, LaneView};
use super::words::{Sign, lane_says};
use crate::glass::{Print, Screen, flat};
use crate::theme::layout;
use crate::tip;
use crate::tokens::{Type, board, size, space};
use crate::widgets::{agent_mark, inline_icon};
use crate::words::Words as _;
use crate::{fill, ids};

const HEADS: &str = "heads";
const RESULTS: &str = "results";
const PINNED: &str = "pinned";

pub(super) fn name_of(lane: &LaneState) -> &str {
    let suffix = format!(", {}", lane.variant);
    lane.name.strip_suffix(&suffix).unwrap_or(&lane.name)
}

pub(super) fn sideways(
    page: &BoardPage,
    row: &str,
    grid: Grid,
    cells: impl IntoIterator<Item = AnyElement>,
) -> Stateful<Div> {
    div()
        .id(ids::board_sideways(row))
        .flex_1()
        .min_w_0()
        .overflow_x_scroll()
        .lock_scroll_axis()
        .track_scroll(&page.aside)
        .child(
            h_flex()
                .flex_none()
                .map(|lanes| {
                    if row == RESULTS {
                        lanes.items_end()
                    } else {
                        lanes.items_start()
                    }
                })
                .w(grid.all_lanes)
                .gap(board::GAP)
                .children(
                    cells
                        .into_iter()
                        .map(|cell| div().flex_none().w(grid.lane).child(cell)),
                ),
        )
}

pub(super) fn cuts(page: &BoardPage, grid: Grid, edge: Pixels, cx: &App) -> [Option<Div>; 2] {
    let moved = page.aside.offset().x < Pixels::ZERO;
    let has_more = grid.all_lanes + page.aside.offset().x > grid.seen + layout::HAIRLINE;
    let before = edge + grid.steps + board::GAP / 2.;
    [
        moved.then(|| cut(cx).left(before)),
        has_more.then(|| cut(cx).right(edge - board::GAP / 2.)),
    ]
}

fn cut(cx: &App) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(layout::HAIRLINE)
        .bg(cx.theme().border)
}

pub(super) fn sign(sign: Sign, id: gpui_kit::ElementId, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let icon = |icon: IconName, ink: Hsla| inline_icon(icon).text_color(ink).into_any_element();
    match sign {
        Sign::Rests => icon(IconName::Clock, fill::idle(cx)),
        Sign::Works => agent_mark(
            ade_core::AgentKind::Claude,
            ade_core::AgentStatus::Working,
            true,
            id,
            cx,
        ),
        Sign::Passed => icon(IconName::Check, theme.success),
        Sign::Failed => icon(IconName::X, theme.danger),
        Sign::Stopped => icon(IconName::CircleStop, theme.muted_foreground),
        Sign::Yours => icon(IconName::Hand, theme.foreground),
    }
}

fn picture(
    lane: &LaneState,
    view: Option<&LaneView>,
    size: Option<(u32, u32)>,
    tall: Pixels,
    cx: &App,
) -> Div {
    let room = div().w_full().h(tall).flex_none();
    match view.and_then(|view| view.screen.clone()) {
        Some(screen) => room.child(screen),
        None => {
            let last = view.and_then(|view| view.last.clone()).map(Print::Shown);
            room.child(flat(&lane.platform, size, last, cx))
        }
    }
}

fn tool(lane: usize, name: &str, icon: IconName, cx: &App) -> Button {
    Button::new(ids::board_lane_tool(lane, name))
        .ghost()
        .xsmall()
        .icon(inline_icon(icon))
        .text_color(fill::idle(cx))
}

fn hold(at: usize, screen: &Entity<Screen>, cx: &App) -> Button {
    let hold = screen.read(cx).live().hold().clone();
    let held = hold.is_held();
    let button = tool(at, "hold", IconName::Hand, cx);
    if held {
        button
            .offered(cx.theme().foreground, cx)
            .accessibility_label(say::board::give_back())
            .tooltip(say::board::give_back())
    } else {
        button
            .accessibility_label(say::board::take_over())
            .tooltip(format!(
                "{}. {}",
                say::board::take_over(),
                say::board::lane_waits_20_seconds()
            ))
    }
    .on_click(move |_, _, _| {
        if held {
            hold.give_back();
        } else {
            hold.take_over();
        }
    })
}

fn head(
    page: &BoardPage,
    run: &RunState,
    at: usize,
    lane: &LaneState,
    grid: Grid,
    cx: &Context<BoardPage>,
) -> AnyElement {
    let theme = cx.theme();
    let quiet = theme.muted_foreground;
    let view = page.lanes.get(at);
    let screen = view.and_then(|view| view.screen.as_ref());
    let is_yours = screen.is_some_and(|screen| screen.read(cx).live().hold().is_held());
    let (mark, says) = lane_says(run, lane, is_yours);
    let going = run.is == RunIs::Going;
    let full: SharedString = lane.name.clone().into();
    let stop = (going && !lane.state.is_over()).then(|| {
        let id = run.id.clone();
        tool(at, "stop", IconName::CircleStop, cx)
            .accessibility_label(say::board::stop_this_lane())
            .tooltip(say::board::stop_this_lane())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.desk.update(cx, |desk, cx| desk.stop_lane(&id, at, cx));
            }))
    });
    let name = h_flex()
        .w_full()
        .min_h(size::ROW_SM)
        .child(
            div()
                .id(ids::board_lane_tool(at, "name"))
                .flex_1()
                .min_w_0()
                .map(|name| {
                    if going {
                        name.truncate()
                    } else {
                        name.line_clamp(2).text_ellipsis()
                    }
                })
                .type_meta()
                .child(SharedString::from(name_of(lane).to_owned()))
                .tooltip(tip::shown(full)),
        )
        .children(screen.map(|screen| hold(at, screen, cx)))
        .children(stop);
    let varied = run.lanes.iter().any(|lane| !lane.variant.is_empty());
    let variant = varied.then(|| {
        div()
            .w_full()
            .h(size::META_LINE)
            .truncate()
            .type_note()
            .text_color(quiet)
            .child(SharedString::from(lane.variant.clone()))
    });
    let ink = match mark {
        Sign::Failed => theme.danger,
        Sign::Yours => theme.foreground,
        _ => quiet,
    };
    let label = format!("{}: {says}", lane.name);
    let said = h_flex()
        .w_full()
        .min_h(board::SAYS + space::S2)
        .items_start()
        .gap(space::S2)
        .type_note()
        .text_color(ink)
        .child(h_flex().flex_none().h(size::META_LINE).child(sign(
            mark,
            ids::board_lane_tool(at, "sign"),
            cx,
        )))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_clamp(2)
                .text_ellipsis()
                .child(SharedString::from(says)),
        );
    v_flex()
        .id(ids::board_lane(at))
        .role(Role::Group)
        .aria_label(label)
        .w_full()
        .child(name)
        .children(variant)
        .when(going, |head| {
            let alike = page.size_like(run, &lane.platform, cx);
            head.child(picture(lane, view, alike, grid.screen, cx).mt(space::S1))
        })
        .child(said.pt(space::S2))
        .test_support()
        .into_any_element()
}

pub(super) fn heads(page: &BoardPage, run: &RunState, grid: Grid, cx: &Context<BoardPage>) -> Div {
    let cells: Vec<AnyElement> = run
        .lanes
        .iter()
        .enumerate()
        .map(|(at, lane)| head(page, run, at, lane, grid, cx))
        .collect();
    let row = if run.is == RunIs::Going {
        HEADS
    } else {
        RESULTS
    };
    let strip = sideways(page, row, grid, cells);
    let named = div()
        .absolute()
        .top_0()
        .left_0()
        .w_full()
        .h(space::S6 + size::ROW_SM.px())
        .child(page.names.watches(&page.scroll, Pixels::ZERO, cx));
    h_flex()
        .relative()
        .w_full()
        .items_start()
        .gap(board::GAP)
        .pt(space::S6)
        .pb(space::S2)
        .border_b_1()
        .border_color(cx.theme().border)
        .child(named)
        .child(div().flex_none().w(grid.steps))
        .child(if grid.is_too_wide() {
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .child(strip)
                .horizontal_scrollbar(&page.aside)
        } else {
            div().flex_1().min_w_0().child(strip)
        })
}

pub(super) fn names(page: &BoardPage, run: &RunState, grid: Grid, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let varied = run.lanes.iter().any(|lane| !lane.variant.is_empty());
    let cells = run.lanes.iter().map(|lane| {
        let variant = varied.then(|| {
            div()
                .h(size::META_LINE)
                .truncate()
                .type_note()
                .text_color(quiet)
                .child(SharedString::from(lane.variant.clone()))
        });
        v_flex()
            .w_full()
            .child(
                div()
                    .truncate()
                    .type_meta()
                    .child(SharedString::from(name_of(lane).to_owned())),
            )
            .children(variant)
            .into_any_element()
    });
    let cells: Vec<AnyElement> = cells.collect();
    h_flex()
        .relative()
        .w_full()
        .items_start()
        .gap(board::GAP)
        .px(grid.edge)
        .py(space::S2)
        .child(div().flex_none().w(grid.steps))
        .child(sideways(page, PINNED, grid, cells))
        .children(cuts(page, grid, grid.edge, cx).into_iter().flatten())
}
