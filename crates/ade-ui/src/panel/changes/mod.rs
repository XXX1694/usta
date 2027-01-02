mod above;
mod also;
mod answers;
mod aside;
mod before_merging;
mod blind;
mod came;
mod columns;
mod comment;
mod dictated;
mod drafting;
mod drafts;
mod enter;
mod file;
mod footer;
mod git;
mod glide;
mod head;
mod index;
mod issue_note;
mod lines;
mod made;
mod merging;
mod message;
mod more;
mod moves;
mod next;
mod one_line;
mod opening;
mod others;
mod parting;
mod passing;
mod pictures;
mod pr;
mod road;
mod sheet;
mod shelf;
mod shown;
mod steps;
mod stopping;
mod takes;
mod taking;
mod timeline;
mod top;
mod unsaved;
mod walk;
mod why;

use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use ade_git::{ChangeKind, FileDiff};
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, ScrollHandle, TestSupportExt, Window, div, list, transparent_black,
};

pub(crate) use self::file::{hidden_lines, story};
pub(crate) use self::head::{file_place, sunk};
pub(crate) use self::lines::side_of;
pub(crate) use self::pr::asks_to_resolve;

use self::answers::{Act, Answers};
use self::columns::Columns;
use self::drafting::Form;
use self::drafts::Draft;
pub(super) use self::drafts::Written;
use self::glide::Glides;
use self::index::Index;
use self::merging::Asks;
use self::next::Foot;
use self::opening::Opening;
use self::parting::Parting;
use self::passing::{Fold, Passing};
use self::road::Road;
use self::sheet::Sheet;
pub(super) use self::shelf::Shelf;
pub(super) use self::shown::Shown;
use self::walk::Stop;
use self::why::Reasons;
use super::Panel;
use crate::cockpit::{Cockpit, CommitWords, GitAction, GitView, ShowFile};
use crate::dialogs::{Question, Weight, ask};
use crate::focus::Walk;
use crate::ids;
use crate::text_size;
use crate::tips::{self, Tip};
use crate::tokens::{review, space};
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
    pub(super) message: Entity<TextareaState>,
    proposed: Option<CommitWords>,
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
    reasons: Reasons,
    opening: Option<Opening>,
    road: Passing<Road>,
    unfolds: Fold,
    presses: Fold,
    words: Fold,
    dots: Fold,
    stood: Option<(SessionId, Arc<GitView>)>,
    parting: Option<Parting>,
    glides: Glides,
    page: ScrollHandle,
}

pub(super) struct Stands {
    foot: Foot,
    answered: Foot,
    road: Option<Road>,
}

impl ReviewState {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Panel>) -> Self {
        let comment = tongue::field(say::panel::comment, window, cx);
        let message = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, review::MESSAGE_LINES)
                .submit_on_enter(true)
                .placeholder(say::panel::commit_message())
        });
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
        cx.subscribe_in(
            &message,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { shift: false, .. } => this.commit_shown(window, cx),
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        )
        .detach();
        cx.observe(&comment, |_, _, cx| cx.notify()).detach();
        cx.observe(&message, |_, _, cx| cx.notify()).detach();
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
            opening: None,
            road: Passing::default(),
            unfolds: Fold::default(),
            presses: Fold::default(),
            words: Fold::default(),
            dots: Fold::default(),
            stood: None,
            parting: None,
            glides: Glides::default(),
            page: ScrollHandle::new(),
            reasons: Reasons::default(),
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
        self.reasons.forget(session);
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
            let view = panel.what_stands(session.id, view, cx);
            let stands = panel.what_it_says(session, &view, cx);
            let listed = panel.what_is_listed(&view, cx);
            panel.follow_files(session.id, Shown::Review(listed), cx);
            panel.lead_to_the_wanted(session.id);
            panel.looks_at_pictures(&view, cx);
            panel.glides_on(cx);
            panel.drop_a_stale_question(session.id, cx);
            panel.keeps_the_groups(session.id, &view, cx);
            let tip = tips::line(Tip::AskAboutALine, &panel.cockpit, cx);
            let review = git::review(panel, session, &view, &stands, cx);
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
            panel.review.stands_still();
            let files = panel.edited_files(session, cx);
            panel.follow_files(session.id, Shown::Edits(files.clone()), cx);
            panel.glides_on(cx);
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
                cx.processor(|panel: &mut Panel, at: usize, window, cx| {
                    panel.file_row(at, window, cx)
                }),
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
