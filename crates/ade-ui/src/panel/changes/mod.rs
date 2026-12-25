mod answers;
mod columns;
mod comment;
mod drafting;
mod drafts;
mod file;
mod footer;
mod git;
mod head;
mod index;
mod lines;
mod merging;
mod more;
mod next;
mod one_line;
mod pictures;
mod pr;
mod sheet;
mod shelf;
mod steps;
mod takes;
mod timeline;
mod walk;

use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use ade_git::{ChangeKind, FileDiff};
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, TestSupportExt, Window, div, list, transparent_black};

pub(crate) use self::file::{hidden_lines, story};
pub(crate) use self::head::{file_place, sunk};
pub(crate) use self::lines::side_of;

use self::answers::{Act, Answers};
use self::columns::Columns;
use self::drafting::Form;
use self::drafts::Draft;
pub(super) use self::drafts::Written;
use self::index::Index;
use self::merging::Asks;
use self::sheet::Sheet;
pub(super) use self::shelf::{Shelf, Shown};
use self::walk::Stop;
use super::Panel;
use crate::cockpit::{Cockpit, GitAction, ShowFile};
use crate::dialogs::{Question, Weight, ask};
use crate::focus::Walk;
use crate::ids;
use crate::text_size;
use crate::tips::{self, Tip};
use crate::tokens::space;
use crate::tongue;
use crate::turning::Deed;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub(super) session: SessionId,
    pub(super) path: String,
    pub(super) line: u32,
    pub(super) removed: bool,
}

pub(super) struct ReviewState {
    columns: Columns,
    pub(super) target: Option<Target>,
    pictures: pictures::Pictures,
    line: Option<one_line::LineEdit>,
    pub(super) comment: Entity<InputState>,
    pub(super) message: Entity<InputState>,
    proposed: Option<String>,
    named_in: say::Tongue,
    writes: bool,
    pub(super) shelf: Shelf,
    index: Index,
    pub(super) wanted: Option<ShowFile>,
    walk: Walk<Stop>,
    lit: Option<Stop>,
    written_for: Option<SessionId>,
    drafts: HashMap<SessionId, Draft>,
    committing: HashMap<SessionId, String>,
    answers: Answers,
    sheet: Sheet,
    asks: Option<Asks>,
    forms: HashMap<SessionId, Form>,
}

impl ReviewState {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Panel>) -> Self {
        let comment = tongue::field(say::panel::comment, window, cx);
        let message =
            cx.new(|cx| InputState::new(window, cx).placeholder(say::panel::commit_message()));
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
        cx.subscribe(&message, |this, _, event: &InputEvent, cx| match event {
            InputEvent::PressEnter { .. } => this.commit_shown(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        })
        .detach();
        for field in [&comment, &message] {
            cx.observe(field, |_, _, cx| cx.notify()).detach();
        }
        let shelf = Shelf::new();
        text_size::keeps_its_rows_whole(shelf.rows(), cx);
        Self {
            columns: Columns::default(),
            target: None,
            pictures: pictures::Pictures::default(),
            line: None,
            comment,
            message,
            proposed: None,
            named_in: say::tongue(),
            writes: false,
            shelf,
            index: Index::default(),
            wanted: None,
            walk: Walk::new(cx),
            lit: None,
            written_for: None,
            drafts: HashMap::new(),
            committing: HashMap::new(),
            answers: Answers::default(),
            sheet: Sheet::default(),
            asks: None,
            forms: HashMap::new(),
        }
    }

    pub(super) fn lets_the_form_go(&mut self, session: SessionId) {
        self.forms.remove(&session);
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        self.drafts.remove(&session);
        self.committing.remove(&session);
        self.answers.forget(session);
        self.sheet.forget(session);
        self.forms.remove(&session);
        self.shelf.forget(session);
        self.index.forget(session);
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
            panel.lead_to_the_wanted(session.id);
            panel.looks_at_pictures(&view, cx);
            panel.drop_a_stale_question(session.id, cx);
            let tip = tips::line(Tip::AskAboutALine, &panel.cockpit, cx);
            let review = git::review(panel, session, &view, cx);
            let Some(tip) = tip else {
                return review;
            };
            v_flex()
                .size_full()
                .child(div().flex_none().px(space::S5).child(tip))
                .child(div().flex_1().min_h_0().child(review))
                .into_any_element()
        }
        None => {
            let files = panel.edited_files(session, cx);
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
    fn lead_to_the_wanted(&mut self, session: SessionId) {
        let wanted = self
            .review
            .wanted
            .take_if(|wanted| wanted.session == session);
        if let Some(wanted) = wanted {
            self.review.shelf.lead_to(&wanted.path);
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
            title: say::panel::discard_changes_in(&file.path).into(),
            note: match file.kind {
                ChangeKind::Added | ChangeKind::Untracked => say::panel::new_file_is_deleted(),
                _ => say::panel::it_goes_back_to(),
            }
            .into(),
            answer: say::panel::discard_changes(),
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
            note: say::window::in_project_folder_on().into(),
            answer: say::panel::merge(),
            weight: Weight::Usual,
        };
        let panel = cx.weak_entity();
        ask(question, window, cx, move |_, cx| {
            let merges = |panel: &mut Self, cx: &mut Context<Self>| {
                let told = (Act::Merge, Deed::MERGE, transparent_black());
                let does = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
                    cockpit.merge_slot(session, cx)
                };
                panel.act_and_answer(session, told, does, cx);
            };
            panel.update(cx, merges).ok();
        });
    }
}
