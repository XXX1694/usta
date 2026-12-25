use std::rc::Rc;

use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Pixels, TestSupportExt, Window, div};

use super::beside::{Block, Face};
use super::document::Document;
use super::sites::{BAR_FROM_TEXT, Shape, columns, row};
use crate::code::source_text;
use crate::syntax::Lang;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;
use crate::{fill, ids};

const CAPTION: usize = 1;
const BUTTONS: usize = 2;

fn face(document: Entity<Document>, was: Shape, is_new: bool, lang: Option<Lang>) -> Face {
    Rc::new(
        move |origin: Pixels, height: Pixels, _: &mut Window, cx: &mut App| {
            let quiet = fill::idle(cx);
            let caption = match is_new {
                true => say::code::nothing_was_here(),
                false => say::code::it_was(),
            };
            let lines = was
                .lines
                .iter()
                .map(|line| row(origin, height).child(source_text(line, lang, cx)));
            let (puts_back, leaves) = (document.clone(), document.clone());
            let back = Button::new(ids::CODE_CHANGE_BACK)
                .label(say::code::put_back())
                .offered(cx.theme().foreground, cx)
                .on_click(move |_, window, cx| {
                    puts_back.update(cx, |document, cx| {
                        document.puts_the_change_back(window, cx);
                    });
                });
            let leave = Button::new(ids::CODE_CHANGE_LEAVE)
                .label(say::common::close())
                .control(cx)
                .on_click(move |_, _, cx| {
                    leaves.update(cx, |document, cx| document.looks_at_the_change(None, cx));
                });
            let shown = height * (CAPTION + was.lines.len()) as f32;
            v_flex()
                .id(ids::CODE_CHANGE)
                .relative()
                .size_full()
                .block_mouse_except_scroll()
                .bg(fill::card(cx))
                .child(
                    row(origin, height)
                        .type_note()
                        .text_color(quiet)
                        .child(caption),
                )
                .child(
                    v_flex()
                        .font_family(cx.theme().mono_font_family.clone())
                        .type_code()
                        .text_color(cx.theme().foreground)
                        .children(lines),
                )
                .child(
                    row(origin, height * BUTTONS as f32)
                        .gap(space::S2)
                        .child(back)
                        .child(leave),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left(origin - BAR_FROM_TEXT)
                        .w(size::STRIPE)
                        .h(shown)
                        .bg(fill::removed(cx)),
                )
                .test_support()
                .into_any_element()
        },
    )
}

pub(super) fn peek(document: &Entity<Document>, window: &Window, cx: &App) -> Option<Block> {
    let read = document.read(cx);
    let (change, was) = read.change_looked_at()?;
    let columns = columns(read.field()?.read(cx), window, cx);
    let is_new = change.old.is_empty();
    let was = match is_new {
        true => Shape::default(),
        false => Shape::of(&was, columns, true),
    };
    let lang = Lang::of_path(&read.path().to_string_lossy());
    Some(Block {
        line: change.new.end.saturating_sub(1),
        is_above: change.new.end == 0,
        rows: CAPTION + was.lines.len() + BUTTONS,
        face: face(document.clone(), was, is_new, lang),
    })
}
