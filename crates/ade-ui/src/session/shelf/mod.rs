mod album;
mod coming;
mod enclosed;
mod face;
mod flight;
mod keys;
mod large;
mod state;
mod telling;
mod tile;

use std::path::{Path, PathBuf};
use std::time::Instant;

use ade_core::{SessionId, enclosed as text};
use ade_words as say;
use gpui_kit::{App, Context, Window};

pub(super) use self::enclosed::enclosed_files;
pub(super) use self::face::shelf;
pub(crate) use self::flight::lifts;
pub(crate) use self::large::open as open_large;
pub(super) use self::state::Shelf;
use self::state::{Landing, Piece, Stands};
use super::SessionView;
use crate::carried;
use crate::motion::{self, turned_at};

const MOST_PROMISED: usize = 512;

fn told(paths: &[PathBuf]) -> String {
    match paths {
        [only] if carried::is_offered(only) => say::session::picture_from_another_app().to_owned(),
        [only] => text::file_name(&only.to_string_lossy()).to_owned(),
        many => say::session::files_dropped(many.len()),
    }
}

fn written(path: &Path, root: Option<&Path>) -> String {
    let inside = root
        .and_then(|root| path.strip_prefix(root).ok())
        .filter(|inside| !inside.as_os_str().is_empty());
    inside.unwrap_or(path).to_string_lossy().into_owned()
}

impl SessionView {
    fn piece(&mut self, stands: Stands, since: Option<Instant>, cx: &Context<Self>) -> Piece {
        self.shelf.next += 1;
        Piece {
            id: self.shelf.next,
            stands,
            source: None,
            read_from: None,
            since,
            gone: None,
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    fn lay(&mut self, session: SessionId, stands: Stands, cx: &mut Context<Self>) -> u64 {
        if let Stands::Here(path) = &stands {
            self.shelf.album.forget(path, cx);
        }
        let takes_the_landing = self.shelf.landing.take().is_some();
        let stands_alone = !self.shelf.holds_anything(session);
        let since = (!takes_the_landing && !stands_alone).then(|| motion::now(cx));
        let piece = self.piece(stands, since, cx);
        let id = piece.id;
        self.shelf.places.entry(session).or_default().push(piece);
        self.shelf_changed(session, cx);
        id
    }

    fn shelf_changed(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.shown == Some(session) {
            self.recall = None;
        }
        self.keep_unsent(session, cx);
        cx.notify();
    }

    pub(in crate::session) fn takes_a_place(
        &mut self,
        path: Option<&Path>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let session = self.cockpit.read(cx).selected_session();
        let Some(session) = session.map(|session| session.id) else {
            return;
        };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.comes_to_the_chat(session, cx));
        if let Some(path) = path {
            self.put_files(session, &[path.to_owned()], window, cx);
        }
        self.focus_composer(window, cx);
    }

    pub fn put_files(
        &mut self,
        session: SessionId,
        paths: &[PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.cockpit.read(cx).state().session(session).is_none() {
            return;
        }
        for path in paths {
            let pieces = self.shelf.pieces(session);
            if pieces.iter().any(|piece| piece.is_made_of(path)) {
                self.shelf.landing = None;
                cx.notify();
            } else if carried::has_to_be_turned(path) {
                self.turn_a_picture(session, path.clone(), window, cx);
            } else {
                self.lay(session, Stands::Here(path.clone()), cx);
            }
        }
    }

    pub(super) fn place_files(
        &mut self,
        session: SessionId,
        files: &[&str],
        cx: &mut Context<Self>,
    ) {
        let root = self.root_of(session, cx);
        let pieces: Vec<Piece> = files
            .iter()
            .map(|file| match &root {
                Some(root) => root.join(file),
                None => PathBuf::from(file),
            })
            .map(|path| self.piece(Stands::Here(path), None, cx))
            .collect();
        self.shelf.take_the_promise_back(session);
        let known = self.shelf.places.entry(session).or_default();
        known.retain(Piece::is_coming);
        known.extend(pieces);
        cx.notify();
    }

    pub(super) fn root_of(&self, session: SessionId, cx: &App) -> Option<PathBuf> {
        let state = self.cockpit.read(cx).state();
        state
            .session(session)
            .map(|session| session.project_root.clone())
    }

    pub(super) fn with_its_files(&self, session: SessionId, words: &str, cx: &App) -> String {
        let root = self.root_of(session, cx);
        let files = self.shelf.files(session);
        let files = files.iter().map(|path| written(path, root.as_deref()));
        text::enclose(words, files)
    }

    pub(super) fn with_its_files_in_a_line(
        &self,
        session: SessionId,
        words: &str,
        cx: &App,
    ) -> String {
        let root = self.root_of(session, cx);
        let files = self.shelf.files(session);
        let files = files.iter().map(|path| written(path, root.as_deref()));
        text::in_a_line(words, files)
    }

    pub fn message(&self, cx: &App) -> String {
        let words = self.composer.read(cx).value();
        match self.shown {
            Some(session) => self.with_its_files(session, &words, cx),
            None => words.to_string(),
        }
    }

    pub fn attached(&self, session: SessionId) -> Vec<PathBuf> {
        self.shelf.files(session)
    }

    pub(super) fn sends_when_it_is_here(
        &mut self,
        now: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let waits = self.shown.filter(|session| self.shelf.waits(*session));
        if let Some(session) = waits {
            self.shelf.promised.insert(session, now);
            if self.comes_back(session, cx) {
                self.resume(session, window, cx);
            }
            cx.notify();
        }
        waits.is_some()
    }

    fn keep_the_promise(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shelf.waits(session) {
            return;
        }
        let Some(now) = self.shelf.promised.remove(&session) else {
            return;
        };
        if self.shown == Some(session) {
            return self.send(now, window, cx);
        }
        let (words, _) = self.drafts.of(session);
        let text = self.with_its_files(session, &words, cx);
        self.drafts.forget(session);
        self.clear_the_shelf(session, cx);
        self.gives_the_draft_back_to(session, cx);
        self.queue_for(session, &text, cx);
    }

    pub(super) fn waits_for_a_file(&self) -> bool {
        self.shown.is_some_and(|session| self.shelf.waits(session))
    }

    pub(super) fn has_nothing_at_all(&self, cx: &App) -> bool {
        self.composer.read(cx).value().is_empty()
            && self.has_nothing_to_say(cx)
            && !self.waits_for_a_file()
    }

    pub(super) fn has_nothing_to_say(&self, cx: &App) -> bool {
        let is_silent = self.composer.read(cx).value().trim().is_empty();
        is_silent
            && self
                .shown
                .is_none_or(|session| self.shelf.files(session).is_empty())
    }

    pub(super) fn clear_the_shelf(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let now = motion::now(cx);
        let pieces = self.shelf.places.get_mut(&session);
        for piece in pieces.into_iter().flatten() {
            piece.gone.get_or_insert(now);
        }
        self.shelf.take_the_promise_back(session);
        self.shelf_changed(session, cx);
    }

    pub fn carry_over(&mut self, paths: Option<&[PathBuf]>, cx: &mut Context<Self>) {
        let now = motion::now(cx);
        let landing = self.shelf.landing.take();
        let was_over = landing.as_ref().is_some_and(|landing| landing.is_over);
        let since = landing.as_ref().and_then(|landing| landing.since);
        self.shelf.landing = match paths {
            Some(_) if was_over => landing,
            Some(paths) => Some(Landing {
                title: say::session::drop_to_add_to(),
                note: told(paths),
                is_over: true,
                since: Some(turned_at(true, since, now)),
            }),
            None => landing.map(|landing| Landing {
                is_over: false,
                since: match was_over {
                    true => Some(turned_at(false, since, now)),
                    false => since,
                },
                ..landing
            }),
        };
        if was_over != paths.is_some() {
            cx.notify();
        }
    }

    fn turn_the_shelf(&mut self, session: SessionId, cx: &App) {
        let now = motion::now(cx);
        if !cx.has_active_drag()
            && let Some(landing) = &mut self.shelf.landing
            && landing.is_over
        {
            landing.is_over = false;
            landing.since = Some(turned_at(false, landing.since, now));
        }
        self.shelf.turn(session, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_of_the_project_is_written_from_its_root() {
        let root = Path::new("/work/harbor_app");
        let inside = Path::new("/work/harbor_app/lib/main.dart");
        assert_eq!(written(inside, Some(root)), "lib/main.dart");
        assert_eq!(written(root, Some(root)), "/work/harbor_app");
        assert_eq!(written(Path::new("/a/b.png"), Some(root)), "/a/b.png");
        assert_eq!(written(inside, None), "/work/harbor_app/lib/main.dart");
    }

    #[test]
    fn the_landing_says_what_will_come() {
        assert_eq!(told(&[PathBuf::from("/a/my shot.png")]), "my shot.png");
        assert_eq!(told(&["/a".into(), "/b".into(), "/c".into()]), "3 files");
    }
}
