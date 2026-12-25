use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, TestSupportExt, div};

use super::page::CodePage;
use super::reasons::Told;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;
use crate::{fill, ids};

pub(super) fn reason(told: Told, cx: &Context<CodePage>) -> impl IntoElement + use<> {
    let acts = told.acts.iter().enumerate().map(|(place, act)| {
        let act = *act;
        Button::new(ids::code_act(place))
            .label(act.label())
            .control(cx)
            .on_click(cx.listener(move |page, _, window, cx| page.acts(act, window, cx)))
    });
    let more = told.more.map(|more| {
        div()
            .flex_none()
            .type_note()
            .text_color(fill::idle(cx))
            .child(more)
    });
    h_flex()
        .id(ids::CODE_REASON)
        .flex_none()
        .w_full()
        .h(size::ROW)
        .px(space::S4)
        .gap(space::S2)
        .bg(fill::inset(cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(cx.theme().foreground)
                .child(told.words),
        )
        .children(acts)
        .children(more)
        .test_support()
}
