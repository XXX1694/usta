use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_lsp::{Event, Lead, LspError, Standing};
use gpui_kit::prelude::*;
use gpui_kit::{ClipboardItem, Context, Entity, Window};

use super::{Asker, Finds, Home, Tongues, home_of};
use crate::closed::Part;
use crate::editor::document::{Document, Happening};
use crate::editor::page::CodePage;
use crate::editor::reasons::{Act, Reason};
use crate::editor::tongue::ask::spot_of;

impl CodePage {
    pub fn tongues(&self) -> &Tongues {
        &self.tongues
    }

    pub fn finds_servers_by(&mut self, finds: Finds) {
        self.tongues.finds_by(finds);
    }

    pub(in crate::editor) fn project_of(&self, path: &Path, cx: &Context<Self>) -> Option<PathBuf> {
        let state = self.cockpit.read(cx).state();
        let sessions = state.sessions().iter().map(|it| &it.project_root);
        let roots = state.projects().iter().map(|it| &it.root).chain(sessions);
        let roots = roots.filter(|root| path.starts_with(root));
        roots.max_by_key(|root| root.as_os_str().len()).cloned()
    }

    fn may_serve(&self, within: &Path, cx: &Context<Self>) -> bool {
        let cockpit = self.cockpit.read(cx);
        let projects = cockpit.state().projects().iter();
        let mut here = projects.filter(|project| within.starts_with(&project.root));
        let is_trusted = here.any(|project| !cockpit.approved_checks(project.id).is_empty());
        is_trusted && !self.tongues.consent.is_refused(within)
            || self.tongues.consent.is_allowed(within)
    }

    pub(in crate::editor) fn speaks_of(
        &mut self,
        document: &Entity<Document>,
        cx: &mut Context<Self>,
    ) {
        let path = document.read(cx).path().to_owned();
        let has_a_text = document.read(cx).field().is_some();
        if !Part::Code.is_open() || !has_a_text || self.tongues.homes.contains_key(&path) {
            return;
        }
        let Some(within) = self.project_of(&path, cx) else {
            return;
        };
        self.tongues.homes.insert(path.clone(), None);
        let found = cx.background_spawn({
            let path = path.clone();
            async move { home_of(&path, &within) }
        });
        let document = document.downgrade();
        cx.spawn(async move |page, cx| {
            let Some(home) = found.await else {
                return;
            };
            page.update(cx, |page, cx| {
                page.tongues.homes.insert(path.clone(), Some(home.clone()));
                if let Some(document) = document.upgrade() {
                    page.is_at_home(&document, &home, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn is_at_home(&mut self, document: &Entity<Document>, home: &Home, cx: &mut Context<Self>) {
        if !self.may_serve(&home.within, cx) {
            return;
        }
        self.listens_to_the_servers(cx);
        let Some(servers) = self.tongues.servers().cloned() else {
            return;
        };
        let path = document.read(cx).path().to_owned();
        let Some(field) = document.read(cx).field().cloned() else {
            return;
        };
        let text = field.read(cx).text().clone();
        servers.opens(&path, &home.within, move || text.to_string().into());
        let (asker, cockpit) = (Asker { servers, path }, self.cockpit.downgrade());
        field.update(cx, |field, _| asker.teaches(field.lsp_mut(), cockpit));
    }

    fn listens_to_the_servers(&mut self, cx: &mut Context<Self>) {
        let Some(mut told) = self.tongues.begins() else {
            return;
        };
        self.tongues.hears = Some(cx.spawn(async move |page, cx| {
            while let Some(event) = told.recv().await {
                let is_here = page.update(cx, |page, cx| page.hears_a_server(event, cx));
                if is_here.is_err() {
                    return;
                }
            }
        }));
    }

    fn hears_a_server(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::Standing(key, standing) => {
                if matches!(standing, Standing::Fallen { .. } | Standing::Resting) {
                    self.forgets_the_mistakes_of(&key.root, cx);
                }
                self.tongues.stands(key, standing);
            }
            Event::Mistakes { path, of, mistakes } => {
                if let Some(document) = self.document(&path).cloned() {
                    document.update(cx, |document, cx| document.has_mistakes(of, mistakes, cx));
                }
            }
        }
        cx.notify();
    }

    fn forgets_the_mistakes_of(&self, root: &Path, cx: &mut Context<Self>) {
        let homes = self.tongues.homes.iter();
        let inside = homes.filter(|(_, home)| home.as_ref().is_some_and(|it| it.key.root == root));
        let inside: Vec<Entity<Document>> = inside
            .filter_map(|(path, _)| self.document(path).cloned())
            .collect();
        for document in inside {
            document.update(cx, |document, cx| document.forgets_the_mistakes(cx));
        }
    }

    pub(in crate::editor) fn tells_the_servers(
        &self,
        document: &Entity<Document>,
        happening: Happening,
        cx: &Context<Self>,
    ) {
        let read = document.read(cx);
        let (Some(servers), Some(field)) = (self.tongues.servers(), read.field()) else {
            return;
        };
        match happening {
            Happening::Typed => {
                let text = field.read(cx).text().clone();
                servers.changes(read.path(), move || text.to_string().into());
            }
            Happening::Saved => servers.is_saved(read.path()),
        }
    }

    pub(in crate::editor) fn speaks_no_more_of(&mut self, path: &Path) {
        self.tongues.homes.remove(path);
        if let Some(servers) = self.tongues.servers() {
            servers.closes(path);
        }
    }

    pub(in crate::editor) fn tells_what_changed_on_the_disk(&mut self, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.selected_session();
        let view = session.and_then(|session| cockpit.git_of(session)).cloned();
        let is_known = match (&view, &self.seen_by_git) {
            (Some(view), Some(known)) => Arc::ptr_eq(view, known),
            (None, _) => true,
            (Some(_), None) => false,
        };
        if is_known {
            return;
        }
        if let (Some(view), Some(servers)) = (&view, self.tongues.servers()) {
            let before = self.seen_by_git.iter().flat_map(|it| &it.snapshot.files);
            let files = view.snapshot.files.iter().chain(before);
            let paths: HashSet<PathBuf> = files
                .map(|file| view.snapshot.root.join(&file.path))
                .collect();
            servers.changed_on_the_disk(paths.into_iter().collect());
        }
        self.seen_by_git = view;
    }

    pub fn reason_of_the_server(&self, path: &Path, cx: &Context<Self>) -> Option<Reason> {
        let home = self.tongues.home(path)?;
        let may_serve = self.may_serve(&home.within, cx);
        self.tongues.reason(path, may_serve)
    }

    pub(in crate::editor) fn answers_about_the_server(
        &mut self,
        act: Act,
        path: &Path,
        cx: &mut Context<Self>,
    ) {
        let Some(home) = self.tongues.home(path).cloned() else {
            return;
        };
        match act {
            Act::StartServer => {
                self.tongues.consent.allows(&home.within);
                for (path, home) in self.tongues.homes.clone() {
                    if let (Some(home), Some(document)) = (home, self.document(&path).cloned()) {
                        self.is_at_home(&document, &home, cx);
                    }
                }
            }
            Act::NotHere => self.tongues.consent.refuses(&home.within),
            Act::StartAgain => {
                if let Some(servers) = self.tongues.servers() {
                    servers.asks_again(home.key);
                }
            }
            Act::CopyInstall => {
                if let Some(Reason::NoServer { install, .. }) = self.reason_of_the_server(path, cx)
                {
                    cx.write_to_clipboard(ClipboardItem::new_string(install.to_owned()));
                }
            }
            Act::CopyLastWords => {
                let words = self.tongues.last_words(path).unwrap_or_default();
                cx.write_to_clipboard(ClipboardItem::new_string(words));
            }
            Act::DoNotShow => self.tongues.consent.keeps_quiet(&home),
            _ => return,
        }
        self.remembers_soon(cx);
        cx.notify();
    }

    pub(in crate::editor) fn seeks_the_missing_servers(&self) {
        if let Some(servers) = self.tongues.servers() {
            for key in self.tongues.missing() {
                servers.asks_again(key);
            }
        }
    }

    pub fn goes_to_the_definition(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(front) = self.front().cloned() else {
            return;
        };
        let read = front.read(cx);
        let (Some(field), Some(servers)) = (read.field(), self.tongues.servers()) else {
            return;
        };
        let (path, cursor) = (read.path().to_owned(), field.read(cx).cursor());
        let found = servers.leads(&path, cursor, Lead::Definition);
        let handle = window.window_handle();
        cx.spawn(async move |page, cx| {
            let found = found.await;
            handle
                .update(cx, |_, window, cx| {
                    page.update(cx, |page, cx| page.has_been_led(found, window, cx))
                        .ok();
                })
                .ok();
        })
        .detach();
    }

    fn has_been_led(
        &mut self,
        found: Result<Vec<ade_lsp::Target>, LspError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match found.unwrap_or_default().as_slice() {
            [] => {
                let words = match self.front().map(|front| front.read(cx).path()) {
                    Some(path) if self.tongues.is_reading(path) => {
                        ade_words::code::reads_the_project()
                    }
                    _ => ade_words::code::no_definition(),
                };
                crate::toasts::push(crate::toasts::Toast::info(words), window, cx);
            }
            [first, ..] => {
                let (path, spot) = (first.path.clone(), spot_of(first));
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_at(path, Some(spot), cx));
            }
        }
    }
}
