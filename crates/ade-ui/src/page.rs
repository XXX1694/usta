use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, div};

use crate::theme::layout;
use crate::tokens::{Type, space};

pub fn column() -> Div {
    v_flex()
        .w_full()
        .max_w(layout::INBOX_WIDTH)
        .mx_auto()
        .px(space::S8)
        .pt(space::S4)
        .pb(space::S12)
        .gap(space::S8)
}

pub fn title(text: impl Into<SharedString>, subtitle: Option<AnyElement>) -> Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(space::S1)
        .child(div().type_heading().font_semibold().child(text.into()))
        .children(subtitle)
}

pub fn section(title: impl Into<SharedString>, count: Option<usize>, cx: &App) -> Div {
    h_flex()
        .gap(space::S2)
        .type_body()
        .child(div().font_semibold().child(title.into()))
        .children(count.map(|count| {
            div()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(count.to_string()))
        }))
}

pub fn subtitle(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
        .into_any_element()
}
