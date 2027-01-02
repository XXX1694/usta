use std::sync::Arc;

use ade_core::{Variant, VariantChecks, VariantGroup};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Pixels, Role, SharedString, TestSupportExt, div};

use super::VariantsPage;
use super::cells;
use super::grid::Grid;
use super::words::came_to;
use crate::ids;
use crate::tokens::{Type, size, space, variants as measure};

const HEAD: &str = "head";

type Cell = fn(&VariantsPage, &VariantGroup, &Variant, Grid, &Context<VariantsPage>) -> AnyElement;

struct Row {
    id: &'static str,
    name: Option<&'static str>,
    says_itself: bool,
    hint: Option<fn() -> &'static str>,
    cell: Cell,
}

fn all(group: &VariantGroup) -> [Row; 8] {
    let row = |id, name, cell| Row {
        id,
        name: Some(name),
        says_itself: false,
        hint: None,
        cell,
    };
    let says_itself = |is_said, row: Row| Row {
        says_itself: is_said,
        ..row
    };
    let mut variants = group.variants.iter();
    let is_checked = !variants.any(|it| matches!(it.proof.checks, VariantChecks::NotYet));
    let checks = row("checks", say::variants::row_checks(), cells::checks);
    let size = row("size", say::variants::row_size(), cells::size);
    [
        Row {
            id: HEAD,
            name: None,
            says_itself: true,
            hint: None,
            cell: cells::head,
        },
        says_itself(is_checked, checks),
        says_itself(true, size),
        row("said", say::variants::row_said(), cells::said),
        row("picture", say::variants::row_picture(), cells::picture),
        row("time", say::variants::row_time(), cells::time),
        Row {
            hint: Some(say::usage::estimate),
            ..row("cost", say::variants::row_cost(), cells::cost)
        },
        row("asked", say::variants::row_asked(), cells::asked),
    ]
}

fn drawn(
    page: &VariantsPage,
    group: &VariantGroup,
    row: Row,
    grid: Grid,
    cx: &Context<VariantsPage>,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let name = |name: &'static str| {
        div()
            .id(ids::variant_row_name(row.id))
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(div().child(name).test_text(name))
            .when_some(row.hint, |name, hint| {
                name.tooltip(move |window, cx| Tooltip::new(hint()).build(window, cx))
            })
            .test_support()
    };
    let beside = grid.names.map(|width| {
        let beside = div().flex_none().w(width);
        beside.children(row.name.map(name))
    });
    let stands_above = grid.names.is_none() && !row.says_itself;
    let above = row.name.filter(|_| stands_above).map(name);
    let cells = group.variants.iter().map(|variant| {
        div()
            .flex_none()
            .w(grid.column)
            .min_w_0()
            .child((row.cell)(page, group, variant, grid, cx))
    });
    let named = (row.id == HEAD).then(|| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(space::S3 + size::TITLE_LINE.px())
            .child(page.names.watches(&page.scroll, Pixels::ZERO, cx))
    });
    v_flex()
        .relative()
        .children(named)
        .id(ids::variant_row(row.id))
        .role(Role::Row)
        .aria_label(row.name.unwrap_or_default())
        .w_full()
        .py(space::S3)
        .gap(space::S2)
        .when(row.name.is_some(), |line| {
            line.border_t_1().border_color(theme.border)
        })
        .children(above)
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap(measure::GAP)
                .children(beside)
                .children(cells),
        )
        .test_support()
}

pub(super) fn names(
    page: &VariantsPage,
    group: &VariantGroup,
    grid: Grid,
    cx: &Context<VariantsPage>,
) -> Div {
    let beside = grid.names.map(|width| div().flex_none().w(width));
    let columns = group.variants.iter().map(|variant| {
        div()
            .flex_none()
            .w(grid.column)
            .min_w_0()
            .child(cells::name(page, variant, cx))
    });
    h_flex()
        .w_full()
        .px(grid.edge)
        .py(space::S2)
        .gap(measure::GAP)
        .children(beside)
        .children(columns)
}

pub(super) fn rows(
    page: &VariantsPage,
    group: &Arc<VariantGroup>,
    grid: Grid,
    cx: &Context<VariantsPage>,
) -> Div {
    let rows = all(group).into_iter();
    let rows: Vec<AnyElement> = rows
        .map(|row| drawn(page, group, row, grid, cx).into_any_element())
        .collect();
    let came = came_to(group).map(|told| {
        let told = SharedString::from(told);
        div()
            .id(ids::VARIANTS_CAME_TO)
            .pt(space::S4)
            .type_meta()
            .tabular()
            .text_color(cx.theme().muted_foreground)
            .child(told.clone())
            .test_text(told)
    });
    v_flex().w_full().children(rows).children(came)
}
