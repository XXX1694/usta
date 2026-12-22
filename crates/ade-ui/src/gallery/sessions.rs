use ade_core::{AgentKind, AgentStatus};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, div};

use super::components::gallery_id;
use crate::fill;
use crate::surface::row_frame;
use crate::tokens::{Type, radius, size, space, width};
use crate::widgets::{agent_mark, inline_icon};

fn quiet_line(label: &'static str, chevron: IconName, count: &'static str, cx: &App) -> Div {
    row_frame()
        .h(size::ROW_SM)
        .w(width::NAME)
        .pl(space::S3 + size::ICON + space::S2)
        .gap(space::S1)
        .type_caption()
        .text_color(cx.theme().muted_foreground)
        .child(label)
        .child(inline_icon(chevron).text_color(fill::idle(cx)))
        .child(div().flex_1())
        .child(count)
}

fn past_row(title: &'static str, trailing: AnyElement, cx: &App) -> Div {
    row_frame()
        .w(width::NAME)
        .text_color(cx.theme().muted_foreground)
        .child(agent_mark(
            AgentKind::Claude,
            AgentStatus::Done,
            false,
            gallery_id("past-mark", title),
            cx,
        ))
        .child(div().flex_1().min_w_0().truncate().type_body().child(title))
        .child(trailing)
}

pub fn past(cx: &App) -> AnyElement {
    let age = |age: &'static str| div().type_caption().child(age).into_any_element();
    let more = Button::new(gallery_id("past", "more"))
        .ghost()
        .xsmall()
        .icon(IconName::Ellipsis)
        .into_any_element();
    v_flex()
        .w_auto()
        .items_start()
        .p(space::S2)
        .gap(space::S0_5)
        .rounded(radius::LG)
        .bg(cx.theme().sidebar)
        .child(quiet_line("Earlier", IconName::ChevronDown, "27", cx))
        .child(past_row("Export statements as PDF", age("8h"), cx))
        .child(past_row("Currency picker shows the wrong symbol", more, cx).bg(fill::hover(cx)))
        .child(quiet_line("Archived", IconName::ChevronRight, "3", cx))
        .into_any_element()
}
