use ade_words as say;
use gpui_kit::component::command::CommandState;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, SharedString, TestSupportExt, div};

use super::asked::Sign;
use crate::tokens::{Type, radius, space};
use crate::{fill, ids};

pub(super) fn nothing_with(words: &str) -> String {
    match words.contains(char::is_whitespace) {
        true => say::commands::nothing_with_the_words(words),
        false => say::commands::nothing_with_the_word(words),
    }
}

pub(super) fn nothing(typed: &str, cx: &App) -> impl IntoElement + use<> {
    let told = nothing_with(typed.trim());
    div()
        .id(ids::PALETTE_NOTHING)
        .w_full()
        .px(space::S2)
        .py(space::S6)
        .truncate()
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(told))
        .test_support()
}

pub(super) fn note(told: SharedString, cx: &App) -> impl IntoElement + use<> {
    div()
        .id(ids::PALETTE_NOTE)
        .w_full()
        .px(space::S4)
        .pb(space::S3)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(told)
        .test_support()
}

pub(super) fn signs(state: &Entity<CommandState>, cx: &App) -> impl IntoElement + use<> {
    let sign = |sign: Sign| {
        let (state, hover) = (state.clone(), fill::hover(cx));
        h_flex()
            .id(ids::palette_sign(sign.letter()))
            .gap(space::S1)
            .px(space::S2)
            .rounded(radius::MD)
            .hover(move |line| line.bg(hover))
            .child(div().text_color(cx.theme().foreground).child(sign.letter()))
            .child(sign.word())
            .on_click(move |_, window, cx| {
                state.update(cx, |state, cx| {
                    state.set_query(sign.letter(), window, cx);
                    state.focus(window, cx);
                });
            })
            .test_support()
    };
    h_flex()
        .w_full()
        .px(space::S2)
        .pb(space::S3)
        .gap(space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .children(Sign::SHOWN.map(sign))
}
