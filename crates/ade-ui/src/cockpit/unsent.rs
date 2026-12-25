use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{SessionId, Store, Unsent};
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
                    this.kept.unsent = unsent;
                    cx.notify();
                })
                .ok();
            }
            Err(error) => tracing::warn!(%error, "words nobody sent yet could not be read"),
        })
        .detach();
    }

    pub fn take_unsent(&mut self) -> HashMap<SessionId, Unsent> {
        std::mem::take(&mut self.kept.unsent)
    }
}
