use std::sync::Arc;

use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, KeyDownEvent, Pixels, Role, TestSupportExt, Window, div, point};

use super::shape::Shape;
use super::tree::Tree;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::shortcuts::FocusComposer;

const PAGE: f32 = 0.85;

impl Tree {
    pub(super) fn keys(&self, rows: Vec<Div>, cx: &Context<Self>) -> impl IntoElement + use<> {
        div()
            .id(ids::COMMITS_KEYS)
            .relative()
            .flex_1()
            .min_h_0()
            .role(Role::List)
            .aria_label(say::commits::commits())
            .on_key_down(cx.listener(|this, event, window, cx| {
                if this.key(event, window, cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .kept_by_keyboard()
            .children(rows)
            .test_support()
            .track_focus(&self.focus)
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if event.keystroke.modifiers.modified() {
            return false;
        }
        let Some((history, shape)) = self
            .laid
            .as_ref()
            .map(|laid| (Arc::clone(&laid.history), Arc::clone(&laid.shape)))
        else {
            return false;
        };
        let Some(last) = history.len().checked_sub(1) else {
            return false;
        };
        let here = self.at.and_then(|id| history.place_of(id));
        let page = self.scroll.bounds().size.height * PAGE;
        let next = match (event.keystroke.key.as_str(), here) {
            ("up", Some(at)) => at.saturating_sub(1),
            ("down", Some(at)) => (at + 1).min(last),
            ("down" | "home", _) => 0,
            ("up" | "end", _) => last,
            ("pagedown", at) => shape.row_at(shape.top(at.unwrap_or(0)) + page).min(last),
            ("pageup", at) => shape.row_at((shape.top(at.unwrap_or(0)) - page).max(Pixels::ZERO)),
            ("enter" | "space", Some(at)) if !event.is_held => {
                if let Some(commit) = history.commit(at) {
                    self.press(commit.id, cx);
                }
                return true;
            }
            ("escape", _) => {
                let closed = self
                    .cockpit(cx)
                    .update(cx, |cockpit, cx| cockpit.leave_commit(cx));
                if !closed {
                    window.dispatch_action(Box::new(FocusComposer), cx);
                }
                return true;
            }
            _ => return false,
        };
        self.at = history.commit(next).map(|commit| commit.id);
        self.bring_into_view(&shape, next);
        true
    }

    fn bring_into_view(&self, shape: &Shape, at: usize) {
        let offset = self.scroll.offset();
        let room = self.scroll.bounds().size.height;
        let (top, bottom) = (shape.top(at), shape.top(at + 1));
        let y = if top + offset.y < Pixels::ZERO {
            -top
        } else if bottom + offset.y > room {
            room - bottom
        } else {
            return;
        };
        self.scroll.set_offset(point(offset.x, y));
    }

    pub fn take_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        cx.notify();
        if self.at.is_none() {
            let history = self.chronicle.read(cx).history();
            self.at = history.and_then(|history| {
                let opened = self
                    .chronicle
                    .read(cx)
                    .opened()
                    .map(|opened| opened.read.id);
                opened.or(history.head())
            });
        }
    }
}
