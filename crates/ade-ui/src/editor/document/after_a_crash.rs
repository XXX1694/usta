use std::sync::Arc;

use ade_files::Torn;
use gpui_kit::{AppContext as _, Context, Window};

use super::{Document, back_in};
use crate::editor::reasons::Reason;

#[derive(Default)]
pub(super) struct AfterACrash {
    torn: Option<Torn>,
    is_restored: bool,
}

impl AfterACrash {
    pub(super) fn why_it_is_unsaved(&self) -> Reason {
        match self.is_restored {
            true => Reason::Restored,
            false => Reason::LeftUnsaved,
        }
    }

    pub(super) fn reason(&self) -> Option<Reason> {
        self.torn.as_ref().map(|_| Reason::Torn)
    }
}

impl Document {
    pub fn comes_after_a_crash(&mut self, torn: Option<Torn>) {
        self.after_a_crash = AfterACrash {
            torn,
            is_restored: true,
        };
    }

    pub fn puts_the_earlier_text_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(torn) = self.after_a_crash.torn.clone() else {
            return;
        };
        let put_back = cx.background_spawn({
            let disk = Arc::clone(&self.disk);
            async move { disk.puts_back(&torn) }
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let is_back = put_back.await;
            back_in(&this, handle, cx, |this, window, cx| {
                if is_back {
                    this.after_a_crash.torn = None;
                    this.looks(window, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn leaves_it_as_it_is(&mut self, cx: &mut Context<Self>) {
        let Some(torn) = self.after_a_crash.torn.take() else {
            return;
        };
        let disk = Arc::clone(&self.disk);
        cx.background_spawn(async move { disk.leaves_as_it_is(&torn) })
            .detach();
        cx.notify();
    }
}
