use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use ade_git::{Merging, Parted, Settled, Side, Sides};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, Window};

use super::CodePage;
use crate::cockpit::{Cockpit, GitAction};
use crate::dialogs::{self, Question, Weight};
use crate::editor::desk::How;
use crate::editor::document::Document;
use crate::editor::merge_bar::{Shown, bar};
use crate::editor::reasons::{Act, Reason};
use crate::editor::sides::Names;
use crate::editor::three;
use crate::fault::{Mend, resolve_the_merge};
use crate::panel::changes::asks_to_resolve;
use crate::theme::layout;
use crate::toasts::{self, Toast};
use crate::tokens::island;

struct Here<'a> {
    session: SessionId,
    root: &'a Path,
    real: &'a Path,
    merging: &'a Merging,
    branch: Option<&'a str>,
}

impl<'a> Here<'a> {
    fn of(cockpit: &'a Cockpit, session: &'a TaskSession) -> Option<Self> {
        let view = cockpit.git_of(session)?;
        Some(Self {
            session: session.id,
            root: &session.project_root,
            real: &view.snapshot.root,
            merging: view.merging.as_deref()?,
            branch: view.snapshot.branch.as_deref(),
        })
    }

    fn is_about(&self, path: &Path) -> bool {
        let name = self.name_of(path);
        name.is_some_and(|name| self.merging.is_about(&name))
    }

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
        Here::of(cockpit, cockpit.selected_session()?)
    }

    fn merge_of<'a>(&self, session: SessionId, cx: &'a App) -> Option<Here<'a>> {
        let cockpit = self.cockpit.read(cx);
        Here::of(cockpit, cockpit.state().session(session)?)
    }

    fn merge_about<'a>(&self, path: &Path, cx: &'a App) -> Option<Here<'a>> {
        let cockpit = self.cockpit.read(cx);
        let all = cockpit.state().sessions().iter();
        let all = cockpit.selected_session().into_iter().chain(all);
        let mut all = all.filter_map(|session| Here::of(cockpit, session));
        all.find(|here| here.is_about(path))
    }

    fn someone_works_in(&self, session: SessionId, cx: &App) -> bool {
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.state().session(session);
        known.is_some_and(|session| cockpit.someone_works_beside(session))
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

    pub(super) fn names_of_the_sides(&self, other: &str, cx: &App) -> Names {
        let here = self.merge_here(cx);
        let view = here.and_then(|here| self.cockpit.read(cx).git_at(here.root));
        Names::of(other, view.and_then(|view| view.server))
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
        let names = self.names_of_the_sides(read.merges_with().unwrap_or_default(), cx);
        Ok(three::three(read, branch, names, result, cx)
            .unwrap_or_else(|| gpui_kit::Empty.into_any_element()))
    }

    pub(super) fn bar_of_the_merge(
        &self,
        document: &Document,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let about = self.merge_about(document.path(), cx);
        let here = about.or_else(|| self.merge_here(cx))?;
        let cockpit = self.cockpit.read(cx);
        let whole = cockpit.code_width() - island::EDGE * 2.;
        let shown = Shown {
            session: here.session,
            merging: here.merging,
            is_busy: cockpit.git_busy(here.session),
            has_an_agent_at_work: self.someone_works_in(here.session, cx),
            is_at_an_open_file: here.left(document.path()).is_some(),
            is_at_a_parted_file: here.is_about(document.path()),
            has_unsaved: !cockpit.unsaved_in(here.session).is_empty(),
            asks: asks_to_resolve(cockpit.state().session(here.session).map(|known| &**known)),
            room: match self.is_in_two(cx) {
                true => whole / 2.,
                false => whole,
            },
        };
        Some(bar(&shown, window, cx).into_any_element())
    }

    pub(super) fn reason_of_the_merge(&self, document: &Document, cx: &App) -> Option<Reason> {
        let here = self.merge_about(document.path(), cx)?;
        let left = here.left(document.path())?;
        let is_being_told = self.settling.as_deref() == Some(document.path());
        match left.sides {
            Sides::OnlyOurs => Some(Reason::GoneThere),
            Sides::OnlyTheirs => Some(Reason::GoneHere),
            Sides::Nobody => Some(Reason::GoneOnBothSides),
            Sides::Both if document.shut().is_some() => Some(Reason::NotByLines),
            Sides::Both if document.has_marks(cx) => Some(Reason::MarksLeft),
            Sides::Both if !is_being_told && document.is_whole(cx) => Some(Reason::NotToldToGit),
            Sides::Both => None,
        }
    }

    pub(super) fn other_side(&self, path: &Path, cx: &App) -> Option<String> {
        Some(self.merge_about(path, cx)?.merging.other.clone())
    }

    pub(super) fn takes_a_side(&mut self, act: Act, path: &Path, cx: &mut Context<Self>) {
        let Some(here) = self.merge_about(path, cx) else {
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
        let next = self.merge_of(session, cx).and_then(|here| {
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

    pub fn finishes_the_merge(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let finishes = move |cockpit: &mut Cockpit, saved, cx: &mut Context<Cockpit>| {
            cockpit.git_act_on_saved(session, GitAction::FinishTheMerge, saved, cx);
        };
        let cockpit = self.cockpit.clone();
        let Some(to_save) = cockpit.read(cx).to_save_in(session) else {
            return cockpit.update(cx, |cockpit, cx| finishes(cockpit, None, cx));
        };
        let saved = self.saves_these(to_save.files.clone(), window, cx);
        cx.spawn(async move |_, cx| {
            if saved.await {
                cockpit.update(cx, |cockpit, cx| finishes(cockpit, Some(to_save), cx));
            }
        })
        .detach();
    }

    pub(crate) fn asks_to_give_up_the_merge(
        &self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.someone_works_in(session, cx) {
            return;
        }
        let question = Question {
            title: say::code::give_up_question().into(),
            note: say::code::give_up_note().into(),
            answer: say::code::give_up(),
            weight: Weight::Destructive,
        };
        let page = cx.weak_entity();
        dialogs::ask(question, window, cx, move |window, cx| {
            page.update(cx, |page, cx| page.gives_up_the_merge(session, window, cx))
                .ok();
        });
    }

    fn gives_up_the_merge(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.someone_works_in(session, cx) {
            let waits = Toast::info(say::code::when_the_agent_stops().to_owned());
            return toasts::push(waits, window, cx);
        }
        let Some(here) = self.merge_of(session, cx) else {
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
            Mend::Ask(session, resolve_the_merge()).run(&cockpit, window, cx);
        });
    }

    pub(super) fn follows_the_merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let giving = self.gives_back.as_ref().map(|(session, _)| *session);
        let cockpit = self.cockpit.read(cx);
        let giving = giving.filter(|session| !cockpit.git_busy(*session));
        let has_failed = giving.is_some_and(|session| {
            let note = cockpit.git_note(session);
            note.is_some_and(|note| note.fault.is_some())
        });
        let is_given_up = giving.is_some_and(|session| self.merge_of(session, cx).is_none());
        let given = self.gives_back.take_if(|_| has_failed || is_given_up);
        if let Some((_, files)) = given.filter(|_| !has_failed) {
            for path in files {
                self.gives_the_file_back(&path, window, cx);
            }
        }
        let is_settled = self.settling.as_ref().is_some_and(|path| {
            let here = self.merge_about(path, cx);
            here.is_none_or(|here| here.left(path).is_none())
        });
        if let Some(path) = self.settling.take_if(|_| is_settled) {
            let here = self.merge_here(cx).filter(|here| here.is_about(&path));
            let session = here.map(|here| here.session);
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

    pub(super) fn settles_the_file(
        &mut self,
        document: &Entity<Document>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let read = document.read(cx);
        let is_to_be_written = read.is_edited() || read.is_of_a_merge();
        if is_to_be_written && !read.is_only_read() {
            return document.update(cx, |document, cx| document.save(window, cx));
        }
        self.tells_git_it_is_settled(document, cx);
    }

    pub(super) fn is_saved_in_a_merge(
        &mut self,
        document: &Entity<Document>,
        cx: &mut Context<Self>,
    ) {
        if self.merge_about(document.read(cx).path(), cx).is_some() {
            self.tells_git_it_is_settled(document, cx);
        }
    }

    fn tells_git_it_is_settled(&mut self, document: &Entity<Document>, cx: &mut Context<Self>) {
        let path = document.read(cx).path().to_owned();
        let here = self.merge_about(&path, cx);
        let root = here.map(|here| here.root.to_owned());
        document.update(cx, |document, cx| document.merges_no_more(cx));
        self.settling = Some(path.clone());
        let settled = cx.background_spawn({
            let path = path.clone();
            async move { ade_git::settle(&path) }
        });
        cx.spawn(async move |page, cx| {
            let settled = settled.await;
            if let Err(error) = &settled {
                tracing::warn!(kind = %error.in_short(), "a settled file was not told to git");
            }
            let is_told = matches!(settled, Ok(Settled::Told));
            page.update(cx, |page, cx| {
                page.settling
                    .take_if(|settling| !is_told && *settling == path);
                if let Some(root) = root {
                    page.cockpit
                        .update(cx, |cockpit, cx| cockpit.refresh_git(&root, cx));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
