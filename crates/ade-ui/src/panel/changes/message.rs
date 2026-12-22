use ade_core::SessionId;
use gpui_kit::{Context, Window};

use crate::cockpit::GitAction;
use crate::panel::Panel;

impl Panel {
    pub(in crate::panel) fn keep_message_per_session(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected = self.cockpit.read(cx).selected();
        if selected == self.review.written_for {
            return;
        }
        let written = self.review.message.read(cx).value().to_string();
        if let Some(left) = self.review.written_for {
            if written.trim().is_empty() {
                self.review.drafts.remove(&left);
            } else {
                self.review.drafts.insert(left, written);
            }
        }
        let kept = selected
            .and_then(|session| self.review.drafts.remove(&session))
            .unwrap_or_default();
        self.review.written_for = selected;
        self.review
            .message
            .update(cx, |message, cx| message.set_value(kept, window, cx));
    }

    pub fn commit(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let written = self.review.message.read(cx).value().to_string();
        let message = written.trim().to_owned();
        if message.is_empty() {
            return;
        }
        let started = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.git_act(session, GitAction::Commit(message), cx)
        });
        if started {
            self.review.committing.insert(session, written);
        }
    }

    pub(in crate::panel) fn committed(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(sent) = self.review.committing.remove(&session) else {
            return;
        };
        if self.review.written_for != Some(session) {
            self.review
                .drafts
                .retain(|owner, kept| *owner != session || *kept != sent);
        } else if self.review.message.read(cx).value() == sent.as_str() {
            self.review
                .message
                .update(cx, |message, cx| message.set_value("", window, cx));
        }
    }
}
