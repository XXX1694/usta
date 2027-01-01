use std::sync::Arc;

use ade_core::{ToolRow, TraceEvent};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Role, TestSupportExt, Window, div};

use super::super::sheet::Sheet;
use super::super::{SessionView, rows};
use crate::ids;
use crate::page;
use crate::tokens::{Type, space};

impl SessionView {
    fn call_now(&self, read: &Arc<TraceEvent>, cx: &Context<Self>) -> (Arc<TraceEvent>, usize) {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|session| state.timeline(session));
        let live = timeline.and_then(|timeline| timeline.event(read.id));
        let row = timeline.and_then(|timeline| timeline.row_of(read.id));
        (live.unwrap_or(read).clone(), row.unwrap_or(usize::MAX))
    }

    fn calls_keys(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .id(ids::CHAT_CALLS_KEYS)
            .absolute()
            .top_0()
            .left_0()
            .size_0()
            .role(Role::List)
            .aria_label(say::called::calls())
            .on_key_down(cx.listener(|view, event, window, cx| {
                if view.calls_key(event, window, cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .test_support()
            .track_focus(self.walk.focus())
            .into_any_element()
    }

    pub(in crate::session) fn calls_list(
        &self,
        sheet: Sheet,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let calls = self.calls.as_ref()?;
        let quiet = |said: &'static str| {
            let said = div()
                .id(ids::CHAT_CALLS_NONE)
                .type_body()
                .text_color(cx.theme().muted_foreground)
                .aria_label(said)
                .child(said)
                .test_support();
            sheet.row(None, said).pt(space::S6).into_any_element()
        };
        let body = match calls.read.as_deref() {
            None => div().into_any_element(),
            Some(read) if read.is_empty() => quiet(say::called::no_calls_yet()),
            Some(read) => {
                let shown = read.shown(&calls.chosen);
                match shown.calls.is_empty() {
                    true => quiet(say::called::no_call_fits()),
                    false => {
                        let rows = shown.calls.into_iter().map(|read| {
                            let (event, ix) = self.call_now(read, cx);
                            let row = ToolRow::of_a_call(event);
                            rows::tools(self, ix, &row, sheet, window, cx)
                        });
                        v_flex()
                            .w_full()
                            .pt(space::S4)
                            .pb(space::S6)
                            .children(rows)
                            .into_any_element()
                    }
                }
            }
        };
        let list = page::scrolled(ids::CHAT_CALLS_LIST, &calls.scroll, body, cx);
        Some(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(self.calls_keys(cx))
                .child(list)
                .into_any_element(),
        )
    }
}
