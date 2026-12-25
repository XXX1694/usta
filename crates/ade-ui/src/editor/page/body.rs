use ade_words as say;
use gpui_kit::component::input::{
    Editor, Enter, Escape, GutterStyle, IndentInline, MoveDown, MoveUp, OutdentInline, RopeExt as _,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, KeyDownEvent, MouseDownEvent, Pixels, ScrollWheelEvent,
    SharedString, div, relative,
};

use super::CodePage;
use crate::editor::beside::{Block, beside};
use crate::editor::disk::Shut;
use crate::editor::document::Document;
use crate::editor::tongue::{menu, naming as naming_of};
use crate::editor::{glow, gutter, saying};
use crate::fill;
use crate::tokens::{Type, size};

const FOUR_DIGITS: usize = 1_000;

impl CodePage {
    pub(super) fn body(
        &self,
        document: &Entity<Document>,
        blocks: Vec<Block>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let read = document.read(cx);
        let Some(field) = read.field() else {
            return shut(read, cx).into_any_element();
        };
        let lines = field.read(cx).text().lines_len();
        let room = match lines < FOUR_DIGITS {
            true => size::DIGIT.px(),
            false => Pixels::ZERO,
        };
        let numbers = GutterStyle::default()
            .with_line_number_color(fill::off(cx))
            .with_active_line_number_color(fill::off(cx));
        let name = read.path().file_name().unwrap_or_default();
        let glow = glow::glow(field, read.lit());
        let marks = gutter::gutter(document, field, cx);
        let saying = saying::saying(read, field, cx);
        let offers = self.offering().map(|offering| menu(offering, field, cx));
        let naming = self.renaming();
        let naming = naming.map(|renaming| naming_of(renaming, field, cx));
        let blocks = beside(field, blocks);
        let field = Editor::new(field)
            .appearance(false)
            .bordered(false)
            .readonly(read.is_only_read())
            .gutter_style(numbers)
            .aria_label(say::code::spoken(name.to_string_lossy()))
            .h(relative(1.));
        div()
            .relative()
            .size_full()
            .pl(room)
            .child(glow)
            .child(field)
            .child(marks)
            .child(saying)
            .child(blocks)
            .children(offers)
            .children(naming)
            .capture_key_down(cx.listener(|page, event: &KeyDownEvent, _, cx| {
                if !event.keystroke.modifiers.platform {
                    page.lets_the_agent_go(cx);
                }
            }))
            .capture_any_mouse_down(cx.listener(|page, _: &MouseDownEvent, _, cx| {
                page.lets_the_agent_go(cx);
            }))
            .on_scroll_wheel(cx.listener(|page, _: &ScrollWheelEvent, _, cx| {
                page.lets_the_agent_go(cx);
            }))
            .capture_action(cx.listener(|page, enter: &Enter, window, cx| {
                if !enter.secondary && page.takes_the_offer(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|page, _: &IndentInline, window, cx| {
                if page.takes_the_offer(window, cx) || page.goes_to_the_next_stop(1, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|page, _: &OutdentInline, _, cx| {
                if page.goes_to_the_next_stop(-1, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|page, _: &MoveUp, _, cx| {
                if page.walks_the_offers(-1, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|page, _: &MoveDown, _, cx| {
                if page.walks_the_offers(1, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|page, _: &Escape, _, cx| {
                let was_open = page.offering().is_some();
                page.offers_no_more(cx);
                if was_open || page.leaves_the_stops(cx) {
                    cx.stop_propagation();
                }
            }))
            .into_any_element()
    }
}

fn shut(document: &Document, cx: &Context<CodePage>) -> impl IntoElement + use<> {
    let name = document.path().file_name().unwrap_or_default();
    let words: SharedString = match document.shut() {
        Some(Shut::NotThere) => say::code::not_there(name.to_string_lossy()).into(),
        Some(Shut::Unreadable) => say::code::not_readable().into(),
        _ => SharedString::default(),
    };
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .type_body()
        .text_color(fill::idle(cx))
        .child(words)
}
