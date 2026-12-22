use gpui_kit::base::{InteractiveElementExt as _, ScrollBounce};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, ScrollHandle, SharedString, Stateful, TestSupportExt, div,
};

use crate::ids;
use crate::surface::grouped;
use crate::theme::layout;
use crate::tokens::{Type, size, space};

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

pub fn scrolled(id: &'static str, scroll: &ScrollHandle, body: impl IntoElement) -> Div {
    let area = div()
        .id(id)
        .size_full()
        .track_scroll(scroll)
        .overflow_y_scroll()
        .lock_scroll_axis()
        .child(body)
        .test_support();
    div()
        .relative()
        .size_full()
        .child(ScrollBounce::new(
            (ElementId::from(id), "bounce"),
            scroll,
            area,
        ))
        .vertical_scrollbar(scroll)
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

pub fn block(
    title: impl Into<SharedString>,
    rows: impl IntoIterator<Item = Stateful<Div>>,
    cx: &App,
) -> Div {
    noted_block(title, None, None, rows, cx)
}

pub fn noted_block(
    title: impl Into<SharedString>,
    note: Option<SharedString>,
    actions: Option<AnyElement>,
    rows: impl IntoIterator<Item = Stateful<Div>>,
    cx: &App,
) -> Div {
    let quiet = cx.theme().muted_foreground;
    v_flex()
        .w_full()
        .gap(space::S2)
        .child(
            h_flex()
                .w_full()
                .gap(space::S6)
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(section(title, None, cx))
                        .children(note.map(|note| div().type_meta().text_color(quiet).child(note))),
                )
                .children(actions.map(|actions| div().flex_none().child(actions))),
        )
        .child(grouped(rows, false, cx))
}

pub fn quiet_row(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    h_flex()
        .id(id)
        .w_full()
        .min_h(size::ROW_TWO)
        .px(space::CARD)
        .py(space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(div().min_w_0().child(text.into()))
}

pub fn setting(
    title: &'static str,
    hint: impl Into<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> Stateful<Div> {
    let hint = hint.into();
    h_flex()
        .id(ids::setting(title))
        .w_full()
        .min_h(size::ROW_TWO)
        .px(space::CARD)
        .py(space::S1)
        .gap(space::S6)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().type_body().child(title))
                .when(!hint.is_empty(), |text| {
                    text.child(
                        div()
                            .type_caption()
                            .text_color(cx.theme().muted_foreground)
                            .child(hint),
                    )
                }),
        )
        .child(div().flex_none().child(control))
}

pub fn subtitle(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
        .into_any_element()
}
