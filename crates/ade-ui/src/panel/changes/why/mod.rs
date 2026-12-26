mod facts;
mod groups;

use std::collections::HashSet;
use std::sync::Arc;

use ade_core::SessionId;
use ade_git::FileDiff;
use ade_git::why::Group;
use ade_words as say;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Task, TestSupportExt, Window, div};

pub(super) use facts::facts;

use super::Target;
use crate::closed::Part;
use crate::cockpit::{Asked, GitView, Why};
use crate::ids;
use crate::panel::Panel;
use crate::segmented::{Segment, segmented};
use crate::tokens::{size, space};

const FEWEST_MESSAGES: usize = 2;

type Sorted = (SessionId, Arc<GitView>, Option<Arc<Vec<Group>>>);

#[derive(Default)]
pub(super) struct Reasons {
    asked: Option<(Target, Option<Why>, bool)>,
    by_messages: HashSet<SessionId>,
    groups: Option<Sorted>,
    reads: Option<Task<()>>,
    sorts: Option<Task<()>>,
}

impl Reasons {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.by_messages.remove(&session);
        self.groups.take_if(|(known, ..)| *known == session);
        self.asked.take_if(|(target, ..)| target.session == session);
    }
}

impl Panel {
    pub(super) fn asks_why(&mut self, cx: &Context<Self>) {
        let Some(target) = self.review.target.clone() else {
            return;
        };
        if !Part::Why.is_open() {
            return;
        }
        let session = target.session;
        let view = self.cockpit.read(cx);
        let view = view
            .state()
            .session(session)
            .and_then(|known| view.git_of(known));
        let files = view.map(|view| view.files.as_slice()).unwrap_or_default();
        let file = files.iter().find(|file| file.path == target.path);
        let asked = Asked {
            path: target.path.clone(),
            before: file.and_then(|file| file.old_path.clone()),
            line: target.line,
            is_removed: target.removed,
        };
        let read = self.cockpit.read(cx).explains(session, asked, cx);
        self.review.reasons.asked = Some((target.clone(), None, false));
        self.review.reasons.reads = Some(cx.spawn(async move |this, cx| {
            let why = read.await;
            this.update(cx, |this, cx| {
                let asked = this.review.reasons.asked.as_mut();
                if let Some(asked) = asked.filter(|(known, ..)| *known == target) {
                    (asked.1, asked.2) = (why, true);
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    fn sorts_by_messages(&mut self, session: SessionId, view: &Arc<GitView>, cx: &Context<Self>) {
        let known = self.review.reasons.groups.as_ref();
        if known.is_some_and(|(of, seen, _)| *of == session && Arc::ptr_eq(seen, view)) {
            return;
        }
        let before = self.review.reasons.groups.take();
        let before = before.filter(|(of, ..)| *of == session);
        let before = before.and_then(|(_, _, groups)| groups);
        self.review.reasons.groups = Some((session, Arc::clone(view), before));
        let files: Vec<FileDiff> = view.files.clone();
        let read = self
            .cockpit
            .read(cx)
            .changes_by_messages(session, files, cx);
        self.review.reasons.sorts = Some(cx.spawn(async move |this, cx| {
            let sorted = read.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                let groups = this.review.reasons.groups.as_mut();
                if let Some((_, _, groups)) = groups.filter(|(of, ..)| *of == session) {
                    *groups = Some(Arc::new(sorted));
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    fn shows_messages(&self, session: SessionId) -> bool {
        Part::Why.is_open() && self.review.reasons.by_messages.contains(&session)
    }

    pub(super) fn keeps_the_groups(
        &mut self,
        session: SessionId,
        view: &Arc<GitView>,
        cx: &Context<Self>,
    ) {
        if self.shows_messages(session) {
            self.sorts_by_messages(session, view, cx);
        }
    }

    pub fn sorts_changes(&mut self, session: SessionId, by_messages: bool, cx: &mut Context<Self>) {
        let known = &mut self.review.reasons.by_messages;
        match by_messages {
            true => known.insert(session),
            false => known.remove(&session),
        };
        cx.notify();
    }
}

pub(super) fn changes(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> AnyElement {
    let files = |cx| super::file_rows(panel, cx);
    let messages = panel.cockpit.read(cx).messages_kept(session);
    if !Part::Why.is_open() || messages < FEWEST_MESSAGES {
        return files(cx);
    }
    let is_sorted = panel.shows_messages(session);
    let this = cx.entity();
    let pick = move |at: &usize, _: &mut Window, cx: &mut App| {
        this.update(cx, |panel, cx| panel.sorts_changes(session, *at == 1, cx));
    };
    let segments = [say::why::by_files(), say::why::by_messages()].map(Segment::new);
    let switch = segmented(ids::WHY_TABS, segments, usize::from(is_sorted), pick, cx);
    let body = match is_sorted {
        true => groups::groups(panel, session, cx),
        false => files(cx),
    };
    v_flex()
        .size_full()
        .child(
            div()
                .id(ids::WHY_SWITCH)
                .flex_none()
                .px(space::S5)
                .h(size::ROW_LG)
                .flex()
                .items_center()
                .child(switch)
                .test_support(),
        )
        .child(div().flex_1().min_h_0().child(body))
        .into_any_element()
}
