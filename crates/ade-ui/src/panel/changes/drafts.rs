use ade_core::SessionId;
use ade_words as say;
use gpui_kit::{App, Context, Window};

use super::Target;
use super::answers::Act;
use crate::cockpit::{Cockpit, GitAction};
use crate::panel::Panel;
use crate::turning::Deed;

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

    pub(super) fn written_message(&self, cx: &App) -> Option<String> {
        let written = self.review.message.read(cx).value();
        Some(written.trim().to_owned()).filter(|written| !written.is_empty())
    }

    pub(super) fn commit_message(&self, cx: &App) -> Option<String> {
        self.written_message(cx)
            .or_else(|| self.review.proposed.clone())
    }

    pub(in crate::panel) fn name_the_commit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = self.cockpit.read(cx);
        let proposed = view
            .selected_session()
            .filter(|_| view.can_commit())
            .and_then(|session| view.commit_subject(session));
        let tongue = say::tongue();
        if proposed == self.review.proposed && tongue == self.review.named_in {
            return;
        }
        self.review.named_in = tongue;
        let shown = proposed
            .clone()
            .unwrap_or_else(|| say::panel::commit_message().to_owned());
        self.review.proposed = proposed;
        self.review.message.update(cx, |message, cx| {
            message.set_placeholder(shown, window, cx);
        });
    }

    pub fn write_the_commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.review
            .message
            .update(cx, |message, cx| message.focus(window, cx));
    }

    pub(super) fn commit_shown(&mut self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.selected().filter(|_| view.can_commit());
        if let Some(session) = shown.filter(|session| !view.git_busy(*session)) {
            self.commit(session, cx);
        }
    }

    pub fn commit(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let written = self.review.message.read(cx).value().to_string();
        let Some(message) = self.commit_message(cx) else {
            return;
        };
        let told = (Act::Commit, Deed::COMMIT, self.ground_of_commit(cx));
        let does = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
            cockpit.git_act(session, GitAction::Commit(message), cx)
        };
        let started = self.act_and_answer(session, told, does, cx);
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
