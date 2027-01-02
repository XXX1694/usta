use std::path::{Path, PathBuf};

use gpui_kit::{Context, KeyDownEvent, Window};

use super::Files;
use super::model::Row;

const PAGE: usize = 12;

impl Files {
    fn row_here(&self) -> Option<(usize, &Row)> {
        let at = self.place_of(self.at.as_deref()?)?;
        Some((at, self.rows.get(at)?))
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let count = self.rows.len();
        let mut at = match self.row_here() {
            Some((at, _)) => at.cast_signed() + by,
            None => 0,
        };
        let way = if by < 0 { -1 } else { 1 };
        at = at.clamp(0, count.cast_signed() - 1);
        while let Some(row) = usize::try_from(at).ok().and_then(|at| self.rows.get(at)) {
            if row.is_a_place() {
                self.at = Some(row.path.to_path_buf());
                break;
            }
            at += way;
        }
        self.brings_into_view();
        cx.notify();
    }

    fn goes_to(&mut self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        if path.is_some() {
            self.at = path;
            self.brings_into_view();
            cx.notify();
        }
    }

    fn goes_right(&mut self, cx: &mut Context<Self>) {
        let Some((at, row)) = self.row_here().map(|(at, row)| (at, row.clone())) else {
            return;
        };
        if !row.is_folder() {
            return;
        }
        if self.model.is_open(&row.path) || self.filter.is_on() {
            let next = self.rows.get(at + 1).filter(|next| next.depth > row.depth);
            let next = next.filter(|next| next.is_a_place());
            self.goes_to(next.map(|next| next.path.to_path_buf()), cx);
        } else {
            self.toggles(&row.path, cx);
        }
    }

    fn goes_left(&mut self, cx: &mut Context<Self>) {
        let Some((at, row)) = self.row_here().map(|(at, row)| (at, row.clone())) else {
            return;
        };
        if row.is_folder() && self.model.is_open(&row.path) && !self.filter.is_on() {
            return self.toggles(&row.path, cx);
        }
        let mut above = self.rows[..at].iter().rev();
        let parent = above.find(|above| above.is_folder() && above.depth < row.depth);
        self.goes_to(parent.map(|parent| parent.path.to_path_buf()), cx);
    }

    fn folder_for_a_new_one(&self) -> PathBuf {
        let root = || self.model.root().to_owned();
        let Some((_, row)) = self.row_here() else {
            return root();
        };
        match row.is_folder() {
            true => row.path.to_path_buf(),
            false => row.path.parent().map_or_else(root, Path::to_owned),
        }
    }

    pub fn names_a_new_here(
        &mut self,
        is_folder: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_gone() {
            return;
        }
        let folder = self.folder_for_a_new_one();
        self.names_a_new(&folder, is_folder, window, cx);
    }

    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();
        if self.naming.is_some() {
            if key == "escape" {
                self.names_no_more(cx);
                self.take_keyboard(window, cx);
                return true;
            }
            return false;
        }
        let held = keystroke.modifiers;
        let here = self.row_here().map(|(_, row)| row.clone());
        if held.platform {
            match (key, here) {
                ("backspace", _) if self.filter.is_on() => self.stops_filtering(cx),
                ("backspace", Some(row)) => self.bins(&row.path, window, cx),
                ("z", _) if !held.shift => self.undoes(window, cx),
                _ => return false,
            }
            return true;
        }
        if held.control || held.function {
            return false;
        }
        match (key, here) {
            ("up", _) => self.step(-1, cx),
            ("down", _) => self.step(1, cx),
            ("pageup", _) => self.step(-PAGE.cast_signed(), cx),
            ("pagedown", _) => self.step(PAGE.cast_signed(), cx),
            ("home", _) => self.goes_to(self.rows.first().map(|row| row.path.to_path_buf()), cx),
            ("end", _) => {
                let last = self.rows.iter().rev().find(|row| row.is_a_place());
                self.goes_to(last.map(|row| row.path.to_path_buf()), cx);
            }
            ("right", _) => self.goes_right(cx),
            ("left", _) => self.goes_left(cx),
            ("enter", _) if self.filter.waits_with_the_enter() => {}
            ("enter", Some(row)) if held.alt || self.filter.is_on() => match row.is_folder() {
                true => self.toggles(&row.path, cx),
                false => self.opens(&row.path, false, cx),
            },
            ("enter" | "f2", Some(row)) => self.names_anew(&row.path, window, cx),
            ("escape", _) if self.filter.is_on() => self.stops_filtering(cx),
            ("escape", _) => self.gives_the_keyboard_back(window, cx),
            ("backspace", _) if self.filter.is_on() => self.takes_a_letter_back(cx),
            _ => {
                let typed = keystroke.key_char.as_deref();
                let letters = typed.filter(|typed| !typed.chars().any(char::is_control));
                let Some(letters) =
                    letters.filter(|letters| *letters != " " || self.filter.is_on())
                else {
                    return false;
                };
                let letters = letters.to_owned();
                self.types(&letters, cx);
            }
        }
        true
    }

    fn gives_the_keyboard_back(&self, window: &mut Window, cx: &mut Context<Self>) {
        let is_code = self.cockpit.read(cx).view() == crate::cockpit::CenterView::Code;
        match is_code {
            true => crate::editor::page::leaving::gives_the_keyboard(window, cx),
            false => window.dispatch_action(Box::new(crate::shortcuts::FocusComposer), cx),
        }
    }
}
