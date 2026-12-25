use std::collections::HashMap;

use ade_core::SessionId;
use ade_core::enclosed::{self, Opened};
use gpui_kit::{App, Context, Window};

use super::SessionView;

#[derive(Clone, Default)]
pub(super) struct Draft {
    text: String,
    goal: bool,
}

#[derive(Default)]
pub(super) struct Drafts(HashMap<SessionId, Draft>);

impl Drafts {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.0.remove(&session);
    }

    pub(super) fn of(&self, session: SessionId) -> (String, bool) {
        self.0
            .get(&session)
            .map(|draft| (draft.text.clone(), draft.goal))
            .unwrap_or_default()
    }

    pub(super) fn put(&mut self, session: SessionId, text: String, goal: bool) {
        self.0.insert(session, Draft { text, goal });
    }

    pub(super) fn take_back(&mut self, session: SessionId, text: String, goal: bool) {
        if !text.trim().is_empty() {
            self.0.entry(session).or_insert(Draft { text, goal });
        }
    }
}

impl SessionView {
    pub fn draft_of(&self, session: SessionId, cx: &App) -> Option<String> {
        let words = self.drafts.0.get(&session).map(|draft| draft.text.as_str());
        let draft = self.with_its_files(session, words.unwrap_or_default(), cx);
        (!draft.is_empty()).then_some(draft)
    }

    pub(super) fn keep_draft(&mut self, cx: &Context<Self>) {
        let Some(left) = self.shown else {
            return;
        };
        let text = self.composer.read(cx).value().to_string();
        let known = self.cockpit.read(cx).state().session(left).is_some();
        if known && !text.trim().is_empty() {
            let goal = self.goal.mode;
            self.drafts.0.insert(left, Draft { text, goal });
        } else {
            self.drafts.forget(left);
        }
    }

    pub(super) fn restore_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self
            .shown
            .and_then(|session| self.drafts.0.remove(&session))
            .unwrap_or_default();
        self.goal.mode = draft.goal;
        self.write_words(draft.text, window, cx);
    }

    pub(super) fn write(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let Opened { words, files } = enclosed::opened(&text);
        if let Some(session) = self.shown {
            self.place_files(session, &files, cx);
        }
        self.write_words(words.to_owned(), window, cx);
    }

    pub(super) fn write_words(
        &mut self,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let end = text.len();
        self.composer.update(cx, |composer, cx| {
            composer.set_value(text, window, cx);
            composer.set_selected_range(end..end, cx);
        });
    }
}
