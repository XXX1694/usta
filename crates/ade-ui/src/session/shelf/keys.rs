use ade_core::SessionId;
use gpui_kit::component::input::Backspace;
use gpui_kit::{Context, Focusable as _, KeyDownEvent, Window};

use super::{Piece, SessionView, large};
use crate::motion;

impl SessionView {
    pub(super) fn piece_key(
        &mut self,
        piece: u64,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.shown else {
            return;
        };
        match event.keystroke.key.as_str() {
            "backspace" | "delete" if event.is_held => {}
            "backspace" | "delete" => self.remove_piece(session, piece, window, cx),
            "enter" | "space" => self.open_piece(session, piece, window, cx),
            "left" => self.step_from(session, piece, -1, window, cx),
            "right" => self.step_from(session, piece, 1, window, cx),
            "escape" => self.focus_composer(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    pub(super) fn remove_piece(
        &mut self,
        session: SessionId,
        piece: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = motion::now(cx);
        let had_the_keyboard = self
            .shelf
            .pieces(session)
            .iter()
            .any(|known| known.id == piece && known.focus.is_focused(window));
        if had_the_keyboard {
            self.step_from(session, piece, 1, window, cx);
        }
        let pieces = self.shelf.places.get_mut(&session);
        let gone = pieces.and_then(|pieces| pieces.iter_mut().find(|known| known.id == piece));
        if let Some(gone) = gone {
            gone.gone.get_or_insert(now);
            self.shelf.take_the_promise_back(session);
            self.shelf_changed(session, cx);
        }
    }

    pub(super) fn open_piece(
        &mut self,
        session: SessionId,
        piece: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pieces = self.shelf.pieces(session).iter();
        let opened = pieces.filter(|known| known.id == piece);
        if let Some(path) = opened.filter_map(Piece::file).next() {
            let files = self.shelf.files(session);
            large::open(&files, path, window, cx);
        }
    }

    fn step_from(
        &mut self,
        session: SessionId,
        piece: u64,
        by: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let there: Vec<&Piece> = self
            .shelf
            .pieces(session)
            .iter()
            .filter(|known| known.is_there())
            .collect();
        let at = there.iter().position(|known| known.id == piece);
        let next = at
            .and_then(|at| at.checked_add_signed(by))
            .and_then(|at| there.get(at));
        match next {
            Some(next) => next.focus.clone().focus(window, cx),
            None if by > 0 => self
                .composer
                .update(cx, |composer, cx| composer.focus(window, cx)),
            None => {}
        }
    }

    pub(in crate::session) fn back_to_the_shelf(
        &mut self,
        _: &Backspace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let composer = self.composer.read(cx);
        let types_there = composer.focus_handle(cx).is_focused(window);
        if !types_there || !composer.value().is_empty() {
            return;
        }
        let pieces = self.shown.map(|session| self.shelf.pieces(session));
        let last = pieces
            .into_iter()
            .flatten()
            .rev()
            .find(|piece| piece.is_there());
        if let Some(last) = last {
            last.focus.clone().focus(window, cx);
            cx.stop_propagation();
        }
    }
}
