mod comment;
mod drafts;
mod file;
mod footer;
mod git;
mod head;
mod lines;
mod shelf;
mod timeline;
mod walk;

use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use ade_git::{ChangeKind, FileDiff};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, FocusHandle, TestSupportExt, Window, div, list};

use self::drafts::Draft;
pub(super) use self::shelf::{Shelf, Shown};
use self::walk::Stop;
use super::Panel;
use crate::cockpit::GitAction;
use crate::dialogs::{Question, Weight, ask};
use crate::focus::Walk;
use crate::ids;

const DISCARD_NOTE: &str =
    "The file goes back to the last commit. Usta keeps the discarded text as a patch.";
const DISCARD_NEW_NOTE: &str = "The new file is deleted. Usta keeps its text as a patch.";
const MERGE_NOTE: &str =
    "The merge is made in the project folder. If files conflict, nothing is changed.";
const PUSH_NOTE: &str =
    "The branch is pushed to origin, then the page for a new pull request opens in the browser.";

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
    pub(super) field: FocusHandle,
    pub(super) shelf: Shelf,
    walk: Walk<Stop>,
    lit: Option<Stop>,
    written_for: Option<SessionId>,
    drafts: HashMap<SessionId, Draft>,
    committing: HashMap<SessionId, String>,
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
            field: cx.focus_handle(),
            shelf: Shelf::new(),
            walk: Walk::new(cx),
            lit: None,
            written_for: None,
            drafts: HashMap::new(),
            committing: HashMap::new(),
        }
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        self.drafts.remove(&session);
        self.committing.remove(&session);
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
        .overflow_hidden()
        .child(panel.diff_keys(cx))
        .child(
            list(
                rows.clone(),
                cx.processor(|panel: &mut Panel, at: usize, _, cx| panel.file_row(at, cx)),
            )
            .size_full(),
        )
        .children(panel.pinned_file(cx))
        .test_support()
        .vertical_scrollbar(rows)
        .into_any_element()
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

    pub fn act(&mut self, session: SessionId, action: GitAction, cx: &mut Context<Self>) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.git_act(session, action, cx);
        });
    }

    pub fn confirm_discard(
        &mut self,
        session: SessionId,
        file: FileDiff,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let question = Question {
            title: format!("Discard the changes in {}?", file.path).into(),
            note: match file.kind {
                ChangeKind::Added | ChangeKind::Untracked => DISCARD_NEW_NOTE,
                _ => DISCARD_NOTE,
            }
            .into(),
            answer: "Discard changes",
            weight: Weight::Destructive,
        };
        let cockpit = self.cockpit.clone();
        ask(question, window, cx, move |_, cx| {
            let file = file.clone();
            cockpit.update(cx, |cockpit, cx| {
                cockpit.git_act(session, GitAction::Discard(file), cx);
            });
        });
    }

    pub fn confirm_merge(
        &mut self,
        session: SessionId,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let question = Question {
            title: title.into(),
            note: MERGE_NOTE.into(),
            answer: "Merge",
            weight: Weight::Usual,
        };
        let cockpit = self.cockpit.clone();
        ask(question, window, cx, move |_, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.merge_slot(session, cx));
        });
    }

    pub fn confirm_open_pr(
        &mut self,
        session: SessionId,
        branch: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let question = Question {
            title: format!("Push {branch} and open a pull request?").into(),
            note: PUSH_NOTE.into(),
            answer: "Push and open",
            weight: Weight::Usual,
        };
        let cockpit = self.cockpit.clone();
        ask(question, window, cx, move |_, cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.git_act(session, GitAction::OpenPr, cx);
            });
        });
    }
}
