use ade_core::SessionId;
use gpui_kit::{Context, Window};

use super::Target;
use crate::cockpit::GitAction;
use crate::panel::Panel;

#[derive(Default)]
pub(super) struct Draft {
    message: String,
    comment: Option<(Target, String)>,
}

impl Draft {
    fn is_empty(&self) -> bool {
        self.message.trim().is_empty() && self.comment.is_none()
    }
}

impl Panel {
    pub(in crate::panel) fn keep_drafts_per_session(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected = self.cockpit.read(cx).selected();
        if selected == self.review.written_for {
            return;
        }
        let comment = self.review.comment.read(cx).value().to_string();
        let left = Draft {
            message: self.review.message.read(cx).value().to_string(),
            comment: self
                .review
                .target
                .take()
                .filter(|_| !comment.trim().is_empty())
                .map(|target| (target, comment)),
        };
        if let Some(session) = self.review.written_for.filter(|_| !left.is_empty()) {
            self.review.drafts.insert(session, left);
        }
        let kept = selected
            .and_then(|session| self.review.drafts.remove(&session))
            .unwrap_or_default();
        let (target, comment) = kept.comment.unzip();
        self.review.written_for = selected;
        self.review.target = target;
        for (field, text) in [
            (&self.review.message, kept.message),
            (&self.review.comment, comment.unwrap_or_default()),
        ] {
            field.update(cx, |field, cx| field.set_value(text, window, cx));
        }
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
            if let Some(kept) = self.review.drafts.get_mut(&session)
                && kept.message == sent
            {
                kept.message.clear();
            }
        } else if self.review.message.read(cx).value() == sent.as_str() {
            self.review
                .message
                .update(cx, |message, cx| message.set_value("", window, cx));
        }
    }
}
