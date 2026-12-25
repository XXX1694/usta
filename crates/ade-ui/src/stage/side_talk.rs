use std::sync::Arc;

use ade_core::{BusEvent, SessionId, Whisper};
use gpui_kit::Context;

use super::Stage;
use crate::tokens::waits;

const SAID: &str = "In `lib/expenses/draft_queue.dart`. I read it at the start of this turn: a draft \
     is kept under its id, and `flush` sends them in the order they were made.";
const NOBODY: &str = "a1";

impl Stage {
    pub(super) fn answers_beside(session: SessionId, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(waits::A_DEED_IS_SEEN).await;
            let said = Whisper {
                agent: NOBODY.to_owned(),
                text: SAID.to_owned(),
            };
            let told = vec![BusEvent::Whisper(session, Arc::new(said))];
            this.update(cx, |stage, cx| stage.tell(told, cx)).ok();
        })
        .detach();
    }
}
