mod comment;
mod drafts;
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

use self::drafts::Draft;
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
            shelf: Shelf::new(),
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
            timeline::changes(panel, &files, cx)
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
