use std::rc::Rc;

use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::command::CommandState;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, SharedString, TestSupportExt, WeakEntity, div};

use super::Palette;
use super::asked::Sign;
use super::fit::Fit;
use crate::key_caps::caps_of;
use crate::tokens::{Type, radius, space};
use crate::words::Words as _;
use crate::{fill, ids};

const TELLS: &str = "cmd-enter";

pub(super) fn under<E: IntoElement>(fit: &Rc<Fit>, shown: E) -> impl IntoElement + use<E> {
    v_flex()
        .w_full()
        .child(fit.edge())
        .child(div().w_full().pt(space::S1).child(shown))
}

pub(super) fn foot(
    told: Option<SharedString>,
    tells: Option<WeakEntity<Palette>>,
    cx: &App,
) -> impl IntoElement + use<> {
    let door = tells.map(|palette| {
        let tell = Button::new(ids::PALETTE_TELL)
            .label(say::commands::new_session_with_these_words())
            .word(cx.theme().muted_foreground, cx)
            .on_click(move |_, window, cx| {
                palette
                    .update(cx, |palette, cx| palette.tells(window, cx))
                    .ok();
            });
        h_flex()
            .flex_none()
            .pb(space::S3)
            .gap(space::S1)
            .child(tell)
            .children(caps_of(TELLS, cx))
    });
    h_flex()
        .w_full()
        .pr(space::S3)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .children(told.map(|told| note(told, cx))),
        )
        .children(door)
}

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

fn asks_for_a_file(sign: Sign) -> bool {
    matches!(sign, Sign::Here | Sign::Line)
}

pub(super) fn signs(
    state: &Entity<CommandState>,
    has_a_file: bool,
    cx: &App,
) -> impl IntoElement + use<> {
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
        .children(
            Sign::SHOWN
                .into_iter()
                .filter(|shown| has_a_file || !asks_for_a_file(*shown))
                .map(sign),
        )
}
