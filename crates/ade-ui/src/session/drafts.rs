use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ade_core::SessionId;
use gpui_kit::{Context, Window};

use super::SessionView;
use super::input::mentioned;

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

    pub(super) fn take_back(&mut self, session: SessionId, text: String, goal: bool) {
        if !text.trim().is_empty() {
            self.0.entry(session).or_insert(Draft { text, goal });
        }
    }
}

impl SessionView {
    pub fn draft_of(&self, session: SessionId) -> Option<String> {
        self.drafts.0.get(&session).map(|draft| draft.text.clone())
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
        self.write(draft.text, window, cx);
    }

    pub(super) fn write(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let end = text.len();
        self.composer.update(cx, |composer, cx| {
            composer.set_value(text, window, cx);
            composer.set_selected_range(end..end, cx);
        });
    }

    pub fn mention_into(
        &mut self,
        session: SessionId,
        paths: &[PathBuf],
        root: Option<&Path>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shown == Some(session) {
            self.mention(paths, root, window, cx);
        } else if !paths.is_empty() && self.cockpit.read(cx).state().session(session).is_some() {
            let draft = self.drafts.0.entry(session).or_default();
            draft.text = mentioned(&draft.text, paths, root);
        }
    }
}
