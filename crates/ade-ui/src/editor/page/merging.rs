use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::SessionId;
use ade_git::{Merging, Parted, Side, Sides};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, Window};

use super::CodePage;
use crate::cockpit::GitAction;
use crate::dialogs::{self, Question, Weight};
use crate::editor::desk::How;
use crate::editor::document::Document;
use crate::editor::merge_bar::{Shown, bar};
use crate::editor::reasons::{Act, Reason};
use crate::editor::three;
use crate::fault::{Mend, RESOLVE_THE_MERGE};
use crate::theme::layout;

struct Here<'a> {
    session: SessionId,
    root: &'a Path,
    real: &'a Path,
    merging: &'a Merging,
    branch: Option<&'a str>,
}

impl Here<'_> {
    fn name_of(&self, path: &Path) -> Option<String> {
        let inside = path.strip_prefix(self.root);
        let inside = inside.or_else(|_| path.strip_prefix(self.real)).ok()?;
        Some(inside.to_string_lossy().into_owned())
    }

    fn left(&self, path: &Path) -> Option<&Parted> {
        self.merging.left_at(&self.name_of(path)?)
    }
}

impl CodePage {
    fn merge_here<'a>(&self, cx: &'a App) -> Option<Here<'a>> {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.selected_session()?;
        let view = cockpit.git_of(session)?;
        Some(Here {
            session: session.id,
            root: &session.project_root,
            real: &view.snapshot.root,
            merging: view.merging.as_deref()?,
            branch: view.snapshot.branch.as_deref(),
        })
    }

    fn is_in_three(&self, document: &Entity<Document>, cx: &App) -> bool {
        let read = document.read(cx);
        let has_room = self.cockpit.read(cx).code_width() >= layout::THREE_PARTS;
        has_room && !self.is_in_two(cx) && read.sides().is_some() && read.stage().is_some()
    }

    pub(super) fn lays_out_the_merge(
        &self,
        document: &Entity<Document>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        document.update(cx, |document, cx| document.lays_out_the_sides(window, cx));
        self.is_in_three(document, cx)
    }

    pub(super) fn with_both_sides(
        &self,
        document: &Entity<Document>,
        result: AnyElement,
        cx: &Context<Self>,
    ) -> Result<AnyElement, AnyElement> {
        if !self.is_in_three(document, cx) {
            return Err(result);
        }
        let branch = self.merge_here(cx).and_then(|here| here.branch);
        let branch = SharedString::from(branch.unwrap_or_default().to_owned());
        let read = document.read(cx);
        Ok(three::three(read, branch, result, cx)
            .unwrap_or_else(|| gpui_kit::Empty.into_any_element()))
    }

    pub(super) fn bar_of_the_merge(
        &self,
        document: &Document,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let here = self.merge_here(cx)?;
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.state().session(here.session)?;
        let shown = Shown {
            session: here.session,
            merging: here.merging,
            is_busy: cockpit.git_busy(here.session),
            has_an_agent_at_work: cockpit.someone_works_beside(session),
            is_at_an_open_file: here.left(document.path()).is_some(),
        };
        Some(bar(&shown, cx).into_any_element())
    }

    pub(super) fn reason_of_the_merge(&self, document: &Document, cx: &App) -> Option<Reason> {
        let here = self.merge_here(cx)?;
        let left = here.left(document.path())?;
        match left.sides {
            Sides::OnlyOurs => Some(Reason::GoneThere),
            Sides::OnlyTheirs => Some(Reason::GoneHere),
            Sides::Nobody => Some(Reason::GoneOnBothSides),
            Sides::Both if document.shut().is_some() => Some(Reason::NotByLines),
            Sides::Both => None,
        }
    }

    pub(super) fn other_side(&self, cx: &App) -> Option<String> {
        Some(self.merge_here(cx)?.merging.other.clone())
    }

    pub(super) fn takes_a_side(&mut self, act: Act, path: &Path, cx: &mut Context<Self>) {
        let Some(here) = self.merge_here(cx) else {
            return;
        };
        let (Some(left), Some(path)) = (here.left(path), here.name_of(path)) else {
            return;
        };
        let side = match (act, left.sides) {
            (Act::KeepMyFile, _) | (Act::DeleteTheFile, Sides::OnlyTheirs) => Side::Ours,
            _ => Side::Theirs,
        };
        let session = here.session;
        self.settling = Some(here.root.join(&path));
        let action = GitAction::TakeASide { path, side };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.git_act(session, action, cx));
    }

    pub fn goes_to_the_next_parted(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = self.merge_here(cx).filter(|here| here.session == session);
        let next = next.and_then(|here| {
            let front = self.path_in_front();
            let left = here.merging.left.iter();
            let left = left.map(|parted| here.root.join(&parted.path));
            let left: Vec<PathBuf> = left.collect();
            let at = left.iter().position(|path| Some(path.as_path()) == front);
            let next = at.map_or(0, |at| (at + 1) % left.len());
            left.into_iter().nth(next)
        });
        if let Some(next) = next {
            self.open(&next, How::ToStay, window, cx);
        }
    }

    pub fn finishes_the_merge(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.git_act(session, GitAction::FinishTheMerge, cx);
        });
    }

    pub(crate) fn asks_to_give_up_the_merge(
        &self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let question = Question {
            title: say::code::give_up_question().into(),
            note: say::code::give_up_note().into(),
            answer: say::code::give_up(),
            weight: Weight::Destructive,
        };
        let page = cx.weak_entity();
        dialogs::ask(question, window, cx, move |_, cx| {
            page.update(cx, |page, cx| page.gives_up_the_merge(session, cx))
                .ok();
        });
    }

    fn gives_up_the_merge(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let Some(here) = self.merge_here(cx).filter(|here| here.session == session) else {
            return;
        };
        let settled = here.merging.settled.iter();
        let left = here.merging.left.iter().map(|parted| &parted.path);
        let files = left.chain(settled).map(|path| here.root.join(path));
        let files: Vec<PathBuf> = files.collect();
        let has_begun = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.git_act(session, GitAction::GiveUpTheMerge, cx)
        });
        if has_begun {
            self.gives_back = Some((session, files));
        }
    }

    pub(in crate::editor) fn gives_the_merge_to_the_agent(
        &self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        window.defer(cx, move |window, cx| {
            Mend::Ask(session, RESOLVE_THE_MERGE.to_owned()).run(&cockpit, window, cx);
        });
    }

    pub(super) fn follows_the_merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let is_given_up = self.gives_back.as_ref().is_some_and(|(session, _)| {
            let known = cockpit.state().session(*session);
            let view = known.and_then(|session| cockpit.git_of(session));
            view.is_none_or(|view| view.merging.is_none()) && !cockpit.git_busy(*session)
        });
        if let Some((_, files)) = self.gives_back.take_if(|_| is_given_up) {
            for path in files {
                self.gives_the_file_back(&path, window, cx);
            }
        }
        let is_settled = self.settling.as_ref().is_some_and(|path| {
            self.merge_here(cx)
                .is_some_and(|here| here.left(path).is_none())
        });
        if let Some(path) = self.settling.take_if(|_| is_settled) {
            let session = self.merge_here(cx).map(|here| here.session);
            let is_in_front = self.path_in_front() == Some(path.as_path());
            if let Some(session) = session.filter(|_| is_in_front) {
                self.goes_to_the_next_parted(session, window, cx);
            }
        }
    }

    fn gives_the_file_back(&self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(document) = self.document(path).cloned() {
            return document.update(cx, |document, cx| {
                document.merges_no_more(cx);
                document.discard(window, cx);
            });
        }
        let (disk, path) = (Arc::clone(&self.disk), path.to_owned());
        cx.background_spawn(async move { disk.forget(disk.next_turn(), &path) })
            .detach();
    }

    pub(super) fn is_saved_in_a_merge(
        &mut self,
        document: &Entity<Document>,
        cx: &mut Context<Self>,
    ) {
        let path = document.read(cx).path().to_owned();
        let Some(here) = self.merge_here(cx) else {
            return;
        };
        let name = here.name_of(&path);
        if !name.is_some_and(|name| here.merging.is_about(&name)) {
            return;
        }
        let root = here.root.to_owned();
        document.update(cx, |document, cx| document.merges_no_more(cx));
        self.settling = Some(path.clone());
        let settled = cx.background_spawn(async move { ade_git::settle(&path) });
        let cockpit = self.cockpit.downgrade();
        cx.spawn(async move |_, cx| {
            if let Err(error) = settled.await {
                tracing::warn!(kind = %error.in_short(), "a settled file was not told to git");
            }
            cockpit
                .update(cx, |cockpit, cx| cockpit.refresh_git(&root, cx))
                .ok();
        })
        .detach();
    }
}
