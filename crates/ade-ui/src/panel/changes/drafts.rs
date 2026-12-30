use std::collections::HashMap;
use std::mem::take;

use ade_core::SessionId;
use ade_words as say;
use gpui_kit::{App, Context, Window};

use super::Target;
use super::answers::Act;
use crate::cockpit::{Cockpit, GitAction, ToSave};
use crate::panel::Panel;
use crate::turning::Deed;

#[derive(Default)]
pub(super) struct Draft {
    pub(super) message: String,
    pub(super) comment: Option<(Target, String)>,
}

impl Draft {
    fn is_empty(&self) -> bool {
        self.message.trim().is_empty() && self.comment.is_none()
    }
}

#[derive(Default)]
pub(in crate::panel) struct Written {
    drafts: HashMap<SessionId, Draft>,
    committing: HashMap<SessionId, String>,
}

impl Panel {
    pub(in crate::panel) fn gives_what_is_written(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Written {
        self.puts_the_drafts_down(cx);
        self.review.written_for = None;
        self.puts_in_the_fields(String::new(), String::new(), window, cx);
        Written {
            drafts: take(&mut self.review.drafts),
            committing: take(&mut self.review.committing),
        }
    }

    pub(in crate::panel) fn takes_what_is_written(
        &mut self,
        written: Written,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.review.drafts = written.drafts;
        self.review.committing = written.committing;
        self.review.written_for = None;
        self.keep_drafts_per_session(window, cx);
        self.name_the_commit(window, cx);
    }

    fn puts_the_drafts_down(&mut self, cx: &App) {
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
    }

    pub(in crate::panel) fn keep_drafts_per_session(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected = self.cockpit.read(cx).panel_session();
        if selected == self.review.written_for {
            return;
        }
        self.puts_the_drafts_down(cx);
        let kept = selected
            .and_then(|session| self.review.drafts.remove(&session))
            .unwrap_or_default();
        let (target, comment) = kept.comment.unzip();
        self.review.written_for = selected;
        self.review.target = target;
        self.puts_in_the_fields(kept.message, comment.unwrap_or_default(), window, cx);
    }

    fn puts_in_the_fields(
        &self,
        message: String,
        comment: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let review = &self.review;
        review
            .message
            .update(cx, |field, cx| field.set_value(message, window, cx));
        review
            .comment
            .update(cx, |field, cx| field.set_value(comment, window, cx));
    }

    pub(super) fn written_message(&self, cx: &App) -> Option<String> {
        let written = self.review.message.read(cx).value();
        Some(written.trim().to_owned()).filter(|written| !written.is_empty())
    }

    pub(super) fn commit_message(&self, cx: &App) -> Option<String> {
        self.written_message(cx)
            .or_else(|| Some(self.review.proposed.as_ref()?.subject.clone()))
    }

    pub(super) fn message_with_the_request(&self, cx: &App) -> Option<String> {
        let written = self.written_message(cx);
        let proposed = self.review.proposed.as_ref()?;
        proposed.with_the_request(written.as_deref())
    }

    pub(super) fn add_the_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(whole) = self.message_with_the_request(cx) else {
            return;
        };
        self.review.message.update(cx, |message, cx| {
            message.set_value(whole, window, cx);
            message.focus(window, cx);
        });
        cx.notify();
    }

    pub(in crate::panel) fn name_the_commit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = self.cockpit.read(cx);
        let session = view.panel_session_in_sight();
        if session.is_some_and(|session| self.is_committing(session, cx)) {
            return;
        }
        let proposed = session
            .filter(|id| view.has_edits(*id))
            .and_then(|id| view.state().session(id))
            .and_then(|session| view.commit_draft(session));
        let tongue = say::tongue();
        if proposed == self.review.proposed && tongue == self.review.named_in {
            return;
        }
        self.review.named_in = tongue;
        let shown = proposed.as_ref().map_or_else(
            || say::panel::commit_message().to_owned(),
            |proposed| proposed.subject.clone(),
        );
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

    pub(super) fn commit_shown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_session_in_sight();
        let shown = shown.filter(|session| view.has_edits(*session));
        if let Some(session) = shown.filter(|session| !view.git_busy(*session)) {
            self.commit(session, window, cx);
        }
    }

    pub fn commit(&mut self, session: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.review.message.read(cx).value().to_string();
        let Some(message) = self.commit_message(cx) else {
            return;
        };
        self.saves_first(session, window, cx, move |panel, saved, cx| {
            panel.commits(session, (message, written), saved, cx);
        });
    }

    fn commits(
        &mut self,
        session: SessionId,
        (message, written): (String, String),
        saved: Option<ToSave>,
        cx: &mut Context<Self>,
    ) {
        let told = (Act::Commit, Deed::COMMIT, self.ground_of_commit(cx));
        let named = message.lines().next().unwrap_or_default().to_owned();
        let does = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
            cockpit.git_act_on_saved(session, GitAction::Commit(message), saved, cx)
        };
        let started = self.act_and_answer(session, told, does, cx);
        if started {
            self.commits_as(session, named);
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
