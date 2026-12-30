use ade_core::SessionId;
use gpui_kit::{Context, KeyDownEvent, Window};

use super::SessionView;
use crate::voice::{self, Spot, joined};

impl SessionView {
    pub(super) fn spot(&self, session: SessionId, cx: &Context<Self>) -> Spot {
        let view = cx.weak_entity();
        Spot::of_a_session(session, move |heard, window, cx| {
            view.update(cx, |view, cx| view.hears_words(session, heard, window, cx))
                .ok();
        })
    }

    pub(super) fn voice_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(session) = self.shown {
            let spot = self.spot(session, cx);
            voice::key_down(&spot, event, window, cx);
        }
    }

    fn hears_words(
        &mut self,
        session: SessionId,
        heard: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shown == Some(session) {
            let written = self.composer.read(cx).value();
            self.write_words(joined(&written, heard), window, cx);
        } else {
            let (written, goal) = self.drafts.of(session);
            self.drafts.put(session, joined(&written, heard), goal);
        }
        self.keep_unsent(session, cx);
    }
}
