use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::Tab;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Pixels, Window, div};

use super::super::page::CodePage;
use crate::ids;
use crate::names::Script;
use crate::theme::layout;
use crate::tokens::{Type, face, size, space};

pub(in crate::editor) fn width(window: &Window, cx: &App) -> Pixels {
    let words = Script::words(face::BODY.px()).reaches(say::code::search(), window, cx);
    words + size::ICON.px() + space::S1 + space::S2 * 2.
}

pub(in crate::editor) fn tab(page: &Entity<CodePage>, cx: &App) -> Option<Tab> {
    let read = page.read(cx);
    read.hunt()?;
    let is_front = read.is_hunting();
    let (bright, quiet) = (cx.theme().foreground, cx.theme().muted_foreground);
    let (shows, closes) = (page.clone(), page.clone());
    let close = Button::new(ids::HUNT_CLOSE)
        .ghost()
        .xsmall()
        .icon(IconName::X)
        .text_color(quiet)
        .tooltip(say::common::close())
        .on_click(move |_, window, cx| {
            closes.update(cx, |page, cx| page.hunts_no_more(window, cx));
        });
    Some(
        Tab::new(ids::HUNT_TAB)
            .selected(is_front)
            .accessibility_label(say::code::search())
            .on_click(move |_, window, cx| {
                shows.update(cx, |page, cx| page.shows_the_hunt(window, cx));
            })
            .relative()
            .flex_none()
            .h_full()
            .px(space::S2)
            .text_color(if is_front { bright } else { quiet })
            .child(
                h_flex()
                    .h_full()
                    .gap(space::S1)
                    .type_body()
                    .whitespace_nowrap()
                    .child(say::code::search())
                    .child(close),
            )
            .when(is_front, |tab| {
                tab.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left(space::S2)
                        .right(space::S2)
                        .h(layout::HAIRLINE)
                        .bg(bright),
                )
            }),
    )
}
