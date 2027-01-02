use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, TestSupportExt, div};

use super::index::Index;
use super::isle;
use super::line::Sought;
use crate::ids;
use crate::tokens::{self, Type as _, press, space};
use crate::words::Words as _;

pub(super) fn nothing(index: &Entity<Index>, sought: &Sought, cx: &App) -> AnyElement {
    let index = index.clone();
    let clear = Button::new(ids::SETTINGS_RESET_SEARCH)
        .label(say::settings::reset_search())
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(move |_, window, cx| {
            index.update(cx, |index, cx| {
                index.seeks_nothing(window, cx);
                cx.notify();
            });
        });
    let told = div()
        .id(ids::SETTINGS_NOTHING)
        .flex_1()
        .min_w_0()
        .child(say::commands::nothing_with_the_words(sought.spelled()))
        .test_support();
    isle::sheet(cx)
        .child(
            h_flex()
                .relative()
                .w_full()
                .gap(space::S4)
                .px(tokens::isle::ASIDE)
                .py(tokens::isle::OVER)
                .type_body()
                .text_color(cx.theme().muted_foreground)
                .child(told)
                .child(clear),
        )
        .into_any_element()
}
