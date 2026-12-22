mod face;

pub(crate) use face::{Glance, header, nested, report, stacked, state_of};

use ade_core::Subagent;
use chrono::Utc;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::items::{Place, Shape, step};
use super::{SessionView, composer};
use crate::fill;
use crate::format::counted;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, inner_ring, radius, space};
use face::STARTING;

const NO_STEPS: &str = "No steps were seen";

pub(super) fn block(
    view: &SessionView,
    ix: usize,
    subagent: &Subagent,
    place: Place,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = subagent.key();
    let joins = |shape: Option<Shape>| shape == Some(Shape::Block);
    let reveal = view.reveal(key, window, cx);
    let glance = Glance {
        subagent,
        state: state_of(subagent, view.shown_status(cx)),
        open: view.is_expanded(key),
        unfolded: reveal.progress(),
        room: composer::room(view.composer_width.get()),
        now: Utc::now(),
    };
    let hover = fill::hover(cx);
    let (first, last) = (!joins(place.before), !joins(place.after));
    let corner = radius::LG - layout::HAIRLINE;
    let closed = !reveal.shown();
    let ring = inner_ring(cx.theme().ring);
    stacked(first, last, cx)
        .child(
            header(ids::subagent(key), &glance, cx)
                .relative()
                .role(Role::Button)
                .aria_label(subagent.task().unwrap_or(subagent.kind()).to_owned())
                .aria_expanded(glance.open)
                .when(first, |head| head.rounded_t(corner))
                .when(last && closed, |head| head.rounded_b(corner))
                .hover(move |style| style.bg(hover))
                .when(view.rings(key, window), |head| head.shadow(ring))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, ix, cx)))
                .children(view.sighted(key))
                .test_support(),
        )
        .when(reveal.shown(), |frame| {
            frame.child(reveal.wrap(inside(view, ix, subagent, window, cx)))
        })
        .into_any_element()
}

fn inside(
    view: &SessionView,
    ix: usize,
    subagent: &Subagent,
    window: &Window,
    cx: &Context<SessionView>,
) -> Div {
    let key = subagent.key();
    let trimmed = usize::try_from(subagent.trimmed()).unwrap_or(usize::MAX);
    let mut before = None;
    let steps: Vec<AnyElement> = subagent
        .items()
        .iter()
        .map(|item| {
            let shape = Shape::of(item);
            let gap = before.map(|_| shape.gap_after(before));
            before = Some(shape);
            div()
                .w_full()
                .type_body()
                .when_some(gap, |row, gap| row.pt(gap))
                .child(step(view, ix, item, window, cx))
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
    nested(cx).child(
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
