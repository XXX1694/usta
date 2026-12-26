use std::sync::Arc;

use ade_core::{BusEvent, BusRecv, SessionId, StoreError, TraceEvent, time};
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;
use super::state::own_words::{Typed, asks_to_go_on, is_said_by_usta};
use crate::layout_memory;

const MOST: usize = 200;

fn event_in(message: &mut BusRecv) -> Option<&mut Arc<TraceEvent>> {
    match message {
        BusRecv::Event(BusEvent::Trace(event)) => Some(event),
        _ => None,
    }
}

impl Cockpit {
    pub(super) fn goes_on_by_a_press(&mut self, session: SessionId) {
        self.state.own_words.was_pressed(session, time::now());
    }

    pub(super) fn signs_own_words(&mut self, batch: &mut [BusRecv], cx: &mut Context<Self>) {
        let mut is_unknown = false;
        for event in batch.iter_mut().filter_map(event_in) {
            if self.state.own_words.answers_a_press(event) {
                let id = event.id;
                layout_memory::change(cx, |kept| {
                    kept.went_on.push(id);
                    let extra = kept.went_on.len().saturating_sub(MOST);
                    kept.went_on.drain(..extra);
                });
            }
            if !asks_to_go_on(event) {
                continue;
            }
            self.recalls_the_presses(cx);
            let signed = self.state.own_words.signs(TraceEvent::clone(event));
            is_unknown |= !is_said_by_usta(&signed);
            *event = Arc::new(signed);
        }
        if is_unknown {
            self.reads_what_the_host_typed(cx);
        }
    }

    pub(super) fn recalls_own_words(&mut self, cx: &mut Context<Self>) {
        self.recalls_the_presses(cx);
        self.reads_what_the_host_typed(cx);
    }

    fn recalls_the_presses(&mut self, cx: &Context<Self>) {
        self.state.own_words.by_a_press = layout_memory::current(cx).went_on;
    }

    fn reads_what_the_host_typed(&self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let read = cx.background_spawn(async move {
            Ok::<_, StoreError>(Typed::at_the_host(&store.sends()?, &store.queue()?))
        });
        cx.spawn(async move |this, cx| match read.await {
            Ok(typed) => {
                this.update(cx, |this, cx| this.learns_what_was_typed(typed, cx))
                    .ok();
            }
            Err(error) => tracing::debug!(%error, "nobody knows what the host typed itself"),
        })
        .detach();
    }

    fn learns_what_was_typed(&mut self, typed: Vec<Typed>, cx: &mut Context<Self>) {
        self.state.own_words.typed = typed;
        for change in self.state.signs_what_is_told() {
            cx.emit(change);
            cx.notify();
        }
    }
}
