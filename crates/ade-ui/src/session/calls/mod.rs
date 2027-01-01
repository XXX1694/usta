mod bar;
mod list;

use std::sync::Arc;

use ade_core::{CallFeed, Chosen, EventId, SessionId};
use gpui_kit::prelude::*;
use gpui_kit::{Context, KeyDownEvent, ScrollHandle, Task, Window};

use super::SessionView;
use super::walk::Spot;
use crate::tokens::waits;

pub(super) struct Calls {
    session: SessionId,
    chosen: Chosen,
    read: Option<Arc<CallFeed>>,
    reading: Option<Task<()>>,
    is_behind: bool,
    is_walked: bool,
    scroll: ScrollHandle,
}

impl SessionView {
    pub fn shows_the_calls(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.shown else {
            return;
        };
        if self.calls_no_more(window, cx) {
            return;
        }
        self.finds_no_more(window, cx);
        self.calls = Some(Calls {
            session,
            chosen: Chosen::default(),
            read: None,
            reading: None,
            is_behind: false,
            is_walked: false,
            scroll: ScrollHandle::new(),
        });
        self.reads_the_calls(cx);
        self.walk.lay(Vec::new(), None, true);
        window.focus(self.walk.focus(), cx);
        cx.notify();
    }

    pub fn is_showing_the_calls(&self) -> bool {
        self.calls.is_some()
    }

    pub(super) fn calls_scroll(&self) -> Option<&ScrollHandle> {
        self.calls.as_ref().map(|calls| &calls.scroll)
    }

    fn calls_in_order(&self) -> Vec<EventId> {
        let calls = self.calls.as_ref();
        let read = calls.and_then(|calls| Some((calls.read.as_deref()?, &calls.chosen)));
        read.map_or_else(Vec::new, |(read, chosen)| {
            let shown = read.shown(chosen);
            shown.calls.iter().map(|call| call.id).collect()
        })
    }

    fn lays_the_calls(&mut self) {
        let order = self.calls_in_order().into_iter().map(Spot::from);
        self.walk.lay(order.collect(), None, true);
    }

    pub(super) fn step_into_calls(&mut self, window: &Window) -> bool {
        let Some(calls) = &self.calls else {
            return false;
        };
        if calls.is_walked && self.walk.is_focused(window) {
            self.lays_the_calls();
        }
        true
    }

    pub(super) fn walks_the_calls(&mut self) {
        if let Some(calls) = &mut self.calls {
            calls.is_walked = true;
        }
    }

    fn begins_to_walk(&mut self) -> bool {
        let Some(calls) = self.calls.as_mut().filter(|calls| !calls.is_walked) else {
            return false;
        };
        calls.is_walked = true;
        self.lays_the_calls();
        true
    }

    pub(super) fn calls_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.keystroke.modifiers.modified() {
            return false;
        }
        let key = event.keystroke.key.as_str();
        if key == "escape" {
            return self.calls_no_more(window, cx);
        }
        let begins = self.begins_to_walk();
        match key {
            "enter" | "space" if !event.is_held => {
                if let Some(call) = self.feed_stop() {
                    self.toggle(call, usize::MAX, cx);
                }
            }
            "down" if begins => {}
            key => return self.walk.step(key) || begins,
        }
        true
    }

    pub fn calls_shown(&self) -> Option<(usize, usize)> {
        let calls = self.calls.as_ref()?;
        let read = calls.read.as_deref()?;
        Some((read.shown(&calls.chosen).calls.len(), read.len()))
    }

    pub(super) fn leaves_the_calls(&mut self) -> bool {
        let was_open = self.calls.take().is_some();
        if was_open {
            self.list.remeasure_items(0..self.list.item_count());
        }
        was_open
    }

    pub fn calls_no_more(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.leaves_the_calls() {
            return false;
        }
        self.focus_composer(window, cx);
        cx.notify();
        true
    }

    pub(super) fn calls_follow(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let own = |calls: &&mut Calls| calls.session == session;
        let Some(calls) = self.calls.as_mut().filter(own) else {
            return;
        };
        if std::mem::replace(&mut calls.is_behind, true) {
            return;
        }
        cx.spawn(async move |view, cx| {
            cx.background_executor()
                .timer(waits::FIND_AFTER_A_STEP)
                .await;
            view.update(cx, |view, cx| {
                let own = |calls: &&Calls| calls.session == session && calls.is_behind;
                if view.calls.as_ref().filter(own).is_some() {
                    view.reads_the_calls(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn reads_the_calls(&mut self, cx: &mut Context<Self>) {
        let Some(calls) = &mut self.calls else {
            return;
        };
        let session = calls.session;
        let whole = self.cockpit.read(cx).whole_chat(session);
        calls.is_behind = false;
        let read = cx.background_spawn(async move {
            let told = whole().told;
            Arc::new(CallFeed::of(told.told_events()))
        });
        calls.reading = Some(cx.spawn(async move |view, cx| {
            let read = read.await;
            view.update(cx, |view, cx| {
                let own = |calls: &&mut Calls| calls.session == session;
                let Some(calls) = view.calls.as_mut().filter(own) else {
                    return;
                };
                calls.reading = None;
                calls.read = Some(read);
                cx.notify();
            })
            .ok();
        }));
    }

    pub fn choose_the_server_of_calls(&mut self, server: Option<String>, cx: &mut Context<Self>) {
        if let Some(calls) = &mut self.calls {
            calls.chosen.server = server;
            cx.notify();
        }
    }

    pub fn only_the_failed_calls(&mut self, only: bool, cx: &mut Context<Self>) {
        if let Some(calls) = &mut self.calls {
            calls.chosen.only_failed = only;
            cx.notify();
        }
    }
}
