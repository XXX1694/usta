use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window};

use crate::closed::Part;
use crate::cockpit::GitAction;
use crate::dialogs::{Naming, Question, Weight, ask, ask_for_name};
use crate::editor::page::leaving;
use crate::fault::{Mend, RESOLVE_THE_MERGE};
use crate::panel::Panel;

const FOR_EXAMPLE: &str = "fix/login-button";

impl Panel {
    pub(super) fn see_the_conflicts(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.state().session(session);
        let view = known.and_then(|session| cockpit.git_of(session));
        let statuses = view.map(|view| view.snapshot.files.as_slice());
        let mut statuses = statuses.unwrap_or_default().iter();
        let first = statuses.find(|file| file.is_conflicted());
        let Some(first) = first.map(|file| file.path.clone()) else {
            return;
        };
        let is_open_here = view.is_some_and(|view| view.merging.is_some()) && Part::Code.is_open();
        let root = known.map(|session| session.project_root.clone());
        if let Some(root) = root.filter(|_| is_open_here) {
            return self.cockpit.update(cx, |cockpit, cx| {
                cockpit.open_at(root.join(&first), None, cx);
            });
        }
        self.review.shelf.lead_to(&first);
        cx.notify();
    }

    pub(super) fn give_up_the_merge(
        &self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page = leaving::page(cx);
        window.defer(cx, move |window, cx| {
            if let Some(page) = page {
                page.update(cx, |page, cx| {
                    page.asks_to_give_up_the_merge(session, window, cx);
                });
            }
        });
    }

    pub(super) fn ask_to_resolve(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        window.defer(cx, move |window, cx| {
            Mend::Ask(session, RESOLVE_THE_MERGE.to_owned()).run(&cockpit, window, cx);
        });
    }

    pub(super) fn confirm_discard_all(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.state().session(session);
        let Some(view) = known.and_then(|session| cockpit.git_of(session)) else {
            return;
        };
        let files = view.files.clone();
        let question = Question {
            title: say::next::discard_every(files.len()).into(),
            note: say::next::discard_note().into(),
            answer: say::next::discard(),
            weight: Weight::Destructive,
        };
        let cockpit = self.cockpit.clone();
        ask(question, window, cx, move |_, cx| {
            let files = files.clone();
            cockpit.update(cx, |cockpit, cx| {
                cockpit.git_act(session, GitAction::DiscardAll(files), cx);
            });
        });
    }

    pub(super) fn name_a_branch(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let field = cx.new(|cx| InputState::new(window, cx).placeholder(FOR_EXAMPLE));
        let naming = Naming {
            title: say::next::new_branch(),
            field,
            answer: say::next::create_branch(),
        };
        let cockpit = self.cockpit.clone();
        ask_for_name(naming, window, cx, move |name, _, cx| {
            let name = name.trim().to_owned();
            if name.is_empty() {
                return;
            }
            cockpit.update(cx, |cockpit, cx| {
                cockpit.git_act(session, GitAction::BeginBranch(name), cx);
            });
        });
    }
}
