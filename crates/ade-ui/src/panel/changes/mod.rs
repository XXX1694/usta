mod file;
mod git;
mod lines;
mod shelf;
mod timeline;

use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use ade_git::FileDiff;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, TestSupportExt, Window, div, list};

pub(super) use self::shelf::{Shelf, Shown};
use super::Panel;
use crate::cockpit::GitAction;
use crate::ids;
use crate::tokens::radius;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub(super) session: SessionId,
    pub(super) path: String,
    pub(super) line: u32,
    pub(super) removed: bool,
}

pub(super) struct ReviewState {
    pub(super) split: bool,
    pub(super) target: Option<Target>,
    pub(super) comment: Entity<InputState>,
    pub(super) message: Entity<InputState>,
    pub(super) shelf: Shelf,
    written_for: Option<SessionId>,
    drafts: HashMap<SessionId, String>,
}

impl ReviewState {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Panel>) -> Self {
        let comment = cx.new(|cx| InputState::new(window, cx).placeholder("Comment for the agent"));
        let message = cx.new(|cx| InputState::new(window, cx).placeholder("Commit message"));
        cx.subscribe_in(
            &comment,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => this.send_comment(window, cx),
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        )
        .detach();
        cx.subscribe(&message, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self {
            split: false,
            target: None,
            comment,
            message,
            shelf: Shelf::new(),
            written_for: None,
            drafts: HashMap::new(),
        }
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        self.drafts.remove(&session);
        self.shelf.forget(session);
        if self
            .target
            .as_ref()
            .is_some_and(|target| target.session == session)
        {
            self.target = None;
        }
    }
}

pub(super) fn changes(panel: &mut Panel, session: &TaskSession, cx: &Context<Panel>) -> AnyElement {
    let view = panel.cockpit.read(cx).git_of(session).map(Arc::clone);
    match view {
        Some(view) => {
            panel.follow_files(session.id, Shown::Review(Arc::clone(&view)));
            git::review(panel, session, &view, cx)
        }
        None => {
            let files = panel.edited_files();
            panel.follow_files(session.id, Shown::Edits(files.clone()));
            timeline::changes(panel, session, &files, cx)
        }
    }
}

fn file_rows(panel: &Panel, cx: &Context<Panel>) -> AnyElement {
    let rows = panel.review.shelf.rows();
    div()
        .id(ids::CHANGES_SCROLL)
        .relative()
        .size_full()
        .child(
            list(
                rows.clone(),
                cx.processor(|panel: &mut Panel, at: usize, _, cx| panel.file_row(at, cx)),
            )
            .size_full(),
        )
        .test_support()
        .vertical_scrollbar(rows)
        .into_any_element()
}

pub fn pointed(path: &str, line: u32, comment: &str) -> String {
    let place = if path.contains(char::is_whitespace) {
        format!("\"{path}\":{line}")
    } else {
        format!("@{path}:{line}")
    };
    format!("{place} {}", comment.trim())
}

impl Panel {
    pub fn shows_split(&self) -> bool {
        self.review.split
    }

    pub fn set_split(&mut self, split: bool, cx: &mut Context<Self>) {
        if self.review.split != split {
            self.review.split = split;
            cx.notify();
        }
    }

    pub fn comment_on(
        &mut self,
        session: SessionId,
        path: String,
        line: u32,
        removed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.review.target = Some(Target {
            session,
            path,
            line,
            removed,
        });
        self.review.comment.update(cx, |comment, cx| {
            comment.set_value("", window, cx);
            comment.focus(window, cx);
        });
        cx.notify();
    }

    pub fn cancel_comment(&mut self, cx: &mut Context<Self>) {
        self.review.target = None;
        cx.notify();
    }

    pub fn send_comment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.review.comment.read(cx).value().trim().to_owned();
        if written.is_empty() {
            return;
        }
        let Some(target) = self.review.target.take() else {
            return;
        };
        let draft = pointed(&target.path, target.line, &written);
        self.review
            .comment
            .update(cx, |comment, cx| comment.set_value("", window, cx));
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.offer_draft(target.session, draft, cx);
        });
        cx.notify();
    }

    pub(super) fn keep_message_per_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    pub fn act(&mut self, session: SessionId, action: GitAction, cx: &mut Context<Self>) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.git_act(session, action, cx);
        });
    }

    pub fn commit(&mut self, session: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let message = self.review.message.read(cx).value().trim().to_owned();
        if message.is_empty() {
            return;
        }
        let started = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.git_act(session, GitAction::Commit(message), cx)
        });
        if started {
            self.review
                .message
                .update(cx, |message, cx| message.set_value("", window, cx));
        }
    }

    pub fn confirm_discard(
        &mut self,
        session: SessionId,
        file: FileDiff,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        let title = format!("Discard the changes in {}?", file.path);
        window.open_alert_dialog(cx, move |alert, _, _| {
            let (cockpit, file) = (cockpit.clone(), file.clone());
            alert
                .rounded(radius::XL)
                .confirm()
                .title(title.clone())
                .description(
                    "The file goes back to the last commit. Usta keeps the discarded text as a patch.",
                )
                .ok_text("Discard")
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, _, cx| {
                    let file = file.clone();
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.git_act(session, GitAction::Discard(file), cx);
                    });
                    true
                })
        });
    }

    pub fn confirm_merge(
        &mut self,
        session: SessionId,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let cockpit = cockpit.clone();
            alert
                .rounded(radius::XL)
                .confirm()
                .title(title.clone())
                .description(
                    "The merge is made in the project folder. If files conflict, nothing is changed.",
                )
                .ok_text("Merge")
                .on_ok(move |_, _, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.merge_slot(session, cx);
                    });
                    true
                })
        });
    }

    pub fn confirm_open_pr(
        &mut self,
        session: SessionId,
        branch: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        let title = format!("Push {branch} and open a pull request?");
        window.open_alert_dialog(cx, move |alert, _, _| {
            let cockpit = cockpit.clone();
            alert
                .rounded(radius::XL)
                .confirm()
                .title(title.clone())
                .description(
                    "The branch is pushed to origin, then the page for a new pull request opens in the browser.",
                )
                .ok_text("Push")
                .on_ok(move |_, _, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.git_act(session, GitAction::OpenPr, cx);
                    });
                    true
                })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::pointed;

    #[test]
    fn a_comment_points_at_its_file_and_line() {
        assert_eq!(
            pointed("src/lib.rs", 42, " rename this \n"),
            "@src/lib.rs:42 rename this"
        );
        assert_eq!(
            pointed("docs/release notes.md", 3, "typo"),
            "\"docs/release notes.md\":3 typo"
        );
    }
}
