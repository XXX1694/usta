use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{SessionId, Store, Unsent, title_of};
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;
use crate::pen::Pen;

#[derive(Default)]
pub(super) struct Kept {
    was_read: bool,
    unsent: HashMap<SessionId, Unsent>,
}

impl Cockpit {
    pub fn store(&self) -> Option<Arc<Store>> {
        self.store.clone()
    }

    pub fn pen(&self) -> Option<Pen> {
        self.pen.clone()
    }

    pub(super) fn read_unsent(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        if std::mem::replace(&mut self.kept.was_read, true) {
            return;
        }
        let read = cx.background_spawn(async move { store.unsent() });
        cx.spawn(async move |this, cx| match read.await {
            Ok(unsent) => {
                this.update(cx, |this, cx| {
                    this.recall_the_titles(&unsent);
                    this.kept.unsent.extend(unsent);
                    cx.notify();
                })
                .ok();
            }
            Err(error) => tracing::warn!(%error, "words nobody sent yet could not be read"),
        })
        .detach();
    }

    fn recall_the_titles(&mut self, unsent: &HashMap<SessionId, Unsent>) {
        for (session, words) in unsent {
            if let Some(title) = words.queued.first().and_then(|task| title_of(task)) {
                self.state.know_the_first_task(*session, title);
            }
        }
    }

    pub fn say_first(&mut self, session: SessionId, words: String, cx: &mut Context<Self>) {
        let unsent = Unsent {
            queued: vec![words],
            ..Unsent::default()
        };
        self.kept.unsent.insert(session, unsent);
        cx.notify();
    }

    pub fn take_unsent(&mut self) -> HashMap<SessionId, Unsent> {
        std::mem::take(&mut self.kept.unsent)
    }
}
