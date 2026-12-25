mod face;

pub(crate) use face::{nested, report, spent, state_of};

use ade_core::Subagent;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::items::{Shape, step};
use super::sheet::Sheet;
use crate::format::counted;
use crate::ids;
use crate::tokens::{Type, space};
use face::STARTING;

const NO_STEPS: &str = "No steps seen";

pub(super) fn inside(
    view: &SessionView,
    ix: usize,
    subagent: &Subagent,
    window: &Window,
    cx: &Context<SessionView>,
) -> Div {
    let key = subagent.key();
    let trimmed = usize::try_from(subagent.trimmed()).unwrap_or(usize::MAX);
    let mut before = None;
    let steps: Vec<AnyElement> = view
        .heard_of(subagent, cx)
        .iter()
        .map(|item| {
            let shape = Shape::of(item);
            let gap = before.map(|_| shape.gap_after(before));
            before = Some(shape);
            div()
                .w_full()
                .type_body()
                .when_some(gap, |row, gap| row.pt(gap))
                .child(step(view, ix, item, Sheet::Inner, window, cx))
                .into_any_element()
        })
        .collect();
    let written = report(subagent, view.readings.get(&key), view.page_room, cx);
    let empty = steps.is_empty() && written.is_none();
    let nothing = if subagent.is_open() {
        STARTING
    } else {
        NO_STEPS
    };
    nested().child(
        v_flex()
            .id(ids::subagent_steps(key))
            .flex_1()
            .min_w_0()
            .gap(space::S2)
            .when(trimmed > 0, |list| {
                list.child(hint(
                    format!("{} not kept", counted(trimmed, "earlier row")),
                    cx,
                ))
            })
            .when(!steps.is_empty(), |list| {
                list.child(v_flex().w_full().children(steps))
            })
            .children(written)
            .when(empty, |list| list.child(hint(nothing.to_owned(), cx)))
            .test_support(),
    )
}

fn hint(text: String, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(text))
}
