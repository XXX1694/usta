use ade_core::{EventId, Picks, QuestionAnswer, TracePayload, UserReply};
use gpui_kit::{ClickEvent, Context, Window};

use super::super::SessionView;

impl SessionView {
    pub fn picks(&self, question: EventId) -> Option<Picks> {
        let picked = self.cards.options(question)?.picked.as_ref()?;
        Some(picked.get())
    }

    pub(super) fn pick(
        &mut self,
        card: EventId,
        option: usize,
        click: Option<&ClickEvent>,
        cx: &mut Context<Self>,
    ) {
        if self.replied.contains(&card) || !self.is_meant(card, click, cx) {
            return;
        }
        let picked = self.cards.options(card);
        if let Some(picked) = picked.and_then(|options| options.picked.as_ref()) {
            picked.set(picked.get().toggled(option));
            cx.notify();
        }
    }

    pub(super) fn send_picks(
        &mut self,
        card: EventId,
        click: Option<&ClickEvent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(picks) = self.picks(card).filter(|picks| !picks.is_empty()) else {
            return;
        };
        let asked = self
            .shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .and_then(|timeline| timeline.event(card));
        let Some((session_id, request_id)) = asked.and_then(|event| match &event.payload {
            TracePayload::Question { request_id, .. } => {
                Some((event.session_id, request_id.clone()))
            }
            _ => None,
        }) else {
            return;
        };
        let reply = UserReply::Question {
            session_id,
            request_id,
            answer: QuestionAnswer::Several { picks },
        };
        self.reply_if_meant(card, click, reply, window, cx);
    }
}
