use std::sync::Arc;

use ade_core::{BusEvent, SessionId, Whisper};
use gpui_kit::Context;

use super::Stage;
use crate::cockpit::question_beside;
use crate::tokens::waits;

const FIRST: &str = "In `lib/expenses/draft_queue.dart`. I read it at the start of this turn: a \
     draft is kept under its id, and `flush` sends them in the order they were made.";
const THEN: &str = "Nobody asks for it by hand: `Connectivity` calls `flush` as soon as there is \
     a network again. What fails stays in the queue.";
const NOBODY: &str = "a1";

pub(super) fn asks(text: &str) -> bool {
    question_beside(text).is_some()
}

impl Stage {
    pub(super) fn whispers(session: SessionId, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(waits::A_DEED_IS_SEEN).await;
            this.update(cx, |stage, cx| {
                let asked = stage.cockpit.read(cx).asked_beside(session).len();
                let text = if asked > 1 { THEN } else { FIRST };
                let said = Whisper {
                    agent: NOBODY.to_owned(),
                    text: text.to_owned(),
                };
                stage.tell(vec![BusEvent::Whisper(session, Arc::new(said))], cx);
            })
            .ok();
        })
        .detach();
    }
}
