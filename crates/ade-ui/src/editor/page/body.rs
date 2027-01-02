use ade_words as say;
use gpui_kit::component::input::{
    Editor, Enter, Escape, GutterStyle, IndentInline, MoveDown, MoveUp, OutdentInline, RopeExt as _,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, DispatchPhase, Entity, HitboxBehavior, MouseDownEvent, Pixels,
    ScrollEvent, SharedString, Window, canvas, div, relative,
};

use super::CodePage;
use crate::editor::beside::{Block, beside};
use crate::editor::disk::Shut;
use crate::editor::document::Document;
use crate::editor::reasons::{Who, told};
use crate::editor::tongue::{menu, naming as naming_of, remedies};
use crate::editor::{find, glow, gutter, path, reason, saying, vim};
use crate::fill;
use crate::tokens::{Type, size, space};

const FOUR_DIGITS: usize = 1_000;

fn hears_the_wheel(page: Entity<CodePage>, over: Entity<Document>) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, under_the_pointer, window, _| {
            window.on_mouse_event(move |wheel: &ScrollEvent, phase, window, cx| {
                let is_over_the_page = under_the_pointer.is_hovered_at(wheel.position, window);
                if phase == DispatchPhase::Capture && is_over_the_page {
                    page.update(cx, |page, cx| page.is_touched(&over, cx));
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl CodePage {
    pub(super) fn who_changed(&self, document: &Entity<Document>, cx: &App) -> Option<String> {
        let read = document.read(cx);
        let at = read.changed_there_at()?;
        self.cockpit.read(cx).hand_in(read.path(), at)
    }

    pub(super) fn shows(
        &self,
        document: &Entity<Document>,
        blocks: Vec<Block>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let read = document.read(cx);
        let mut parts = vec![path::path(self, read, cx).into_any_element()];
        let is_front = self.front() == Some(document);
        if let Some(finding) = self.finding.as_ref().filter(|_| is_front) {
            parts.push(find::bar(finding, cx).into_any_element());
        }
        parts.extend(self.bar_of_the_merge(read, window, cx));
        let other = read.merges_with().map(str::to_owned);
        let mut reasons = read.reasons();
        let of_the_merge = self.reason_of_the_merge(read, cx);
        let who = match of_the_merge {
            Some(_) => self.other_side(read.path(), cx),
            None => other.or_else(|| self.who_changed(document, cx)),
        };
        reasons.extend(of_the_merge);
        let of_the_server = |document: &Document| self.reason_of_the_server(document.path(), cx);
        let of_the_front = self.front().map(|front| of_the_server(front.read(cx)));
        let of_the_server = of_the_server(read);
        let is_asked_in_front = !is_front && of_the_front == Some(of_the_server);
        reasons.extend(of_the_server.filter(|_| !is_asked_in_front));
        reasons.extend(self.reason_of_the_sweep(read.path()));
        let body = self.body(document, blocks, cx);
        let (body, is_in_three) = match self.with_both_sides(document, body, cx) {
            Ok(whole) => (whole, true),
            Err(body) => (body, false),
        };
        if is_in_three {
            reasons.retain(|reason| !reason.is_of_a_place());
        }
        let is_a_branch = of_the_merge.is_some() || read.merges_with().is_some();
        let named = who.as_deref().map(|who| match is_a_branch {
            true => Who::Branch(who),
            false => Who::Agent(who),
        });
        if let Some(told) = told(&reasons, named) {
            let losses = read.losses(cx);
            let other = read.merges_with();
            let names = other.map(|other| self.names_of_the_sides(other, cx));
            let of_the_merge = losses.as_deref().zip(names.as_ref());
            let reason = reason::reason(told, who.as_deref(), of_the_merge, cx);
            parts.push(reason.into_any_element());
        }
        let body = div()
            .flex_1()
            .min_h_0()
            .when(!is_in_three, |body| body.pt(space::S1))
            .child(body);
        parts.push(body.into_any_element());
        parts
    }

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
        let block = vim::block(self, field, cx);
        let is_front = self.front() == Some(document);
        let offers = self.offering().filter(|_| is_front);
        let offers = offers.map(|offering| menu(offering, field, cx));
        let mending = self.mending().filter(|_| is_front);
        let mending = mending.map(|mending| remedies(mending, field, cx));
        let naming = self.renaming().filter(|_| is_front);
        let naming = naming.map(|renaming| naming_of(renaming, field, cx));
        let blocks = beside(field, blocks);
        let (pressed, scrolled) = (document.clone(), document.clone());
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
            .children(block)
            .child(marks)
            .child(saying)
            .child(blocks)
            .children(offers)
            .children(mending)
            .children(naming)
            .child(hears_the_wheel(cx.entity(), scrolled))
            .capture_any_mouse_down(cx.listener(move |page, _: &MouseDownEvent, _, cx| {
                page.is_touched(&pressed, cx);
                page.is_pressed_by_the_mouse();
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
                let was_open = page.offering().is_some() || page.mending().is_some();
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
