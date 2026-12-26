use ade_git::{ChangeKind, FileDiff};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, KeyDownEvent, Role, TestSupportExt, Window, div, px};

use super::lines::{place_of, split_rows};
use super::shown::Shown;
use crate::cockpit::GitAction;
use crate::ids;
use crate::panel::Panel;
use crate::shortcuts::FocusComposer;
use crate::theme::layout;
use crate::tokens::size;

const PAGE: f32 = 0.85;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    Head(usize),
    Line { file: usize, hunk: u32, at: usize },
}

impl Stop {
    fn file(self) -> usize {
        match self {
            Stop::Head(file) | Stop::Line { file, .. } => file,
        }
    }
}

fn lines_of(at: usize, file: &FileDiff, split: bool) -> Vec<Stop> {
    let mut left = layout::REVIEW_LINES;
    let mut stops = Vec::new();
    for hunk in &file.hunks {
        let shown = hunk.lines.len().min(left);
        left -= shown;
        let lines = &hunk.lines[..shown];
        let rows = if split {
            split_rows(lines).len()
        } else {
            lines.len()
        };
        stops.extend((0..rows).map(|row| Stop::Line {
            file: at,
            hunk: hunk.old_start,
            at: row,
        }));
    }
    stops
}

impl Panel {
    fn diff_stops(&self) -> Vec<Stop> {
        let shelf = &self.review.shelf;
        let Some((session, shown)) = shelf.shown() else {
            return Vec::new();
        };
        let mut stops = Vec::new();
        for (at, content) in shelf.contents().iter().enumerate() {
            stops.push(Stop::Head(at));
            let Shown::Review(view) = shown else {
                continue;
            };
            if let Some(file) = view.files.get(at)
                && !self.is_viewed(*session, &file.path, *content)
            {
                stops.extend(lines_of(at, file, self.shows_split()));
            }
        }
        stops
    }

    pub(in crate::panel) fn step_into_diff(&mut self, window: &Window) {
        self.review.lit = None;
        if !self.review.walk.is_focused(window) {
            return;
        }
        let stops = self.diff_stops();
        let top = self.review.shelf.rows().logical_scroll_top().item_ix;
        self.review.walk.lay(stops, Some(Stop::Head(top)), true);
        self.review.lit = self.review.walk.here();
    }

    pub(super) fn is_lit(&self, stop: Stop) -> bool {
        self.review.lit == Some(stop)
    }

    pub(super) fn walks_in(&self, file: usize) -> bool {
        self.review.walk.here().map_or(0, Stop::file) == file
    }

    pub(super) fn sighted(&self, stop: Stop) -> Option<impl IntoElement + use<>> {
        let under = match stop {
            Stop::Head(_) => px(0.),
            Stop::Line { .. } => size::ROW_XL + layout::HAIRLINE,
        };
        let walk = &self.review.walk;
        walk.is_here(stop)
            .then(|| walk.sight_in_list(self.review.shelf.rows(), under, px(0.)))
    }

    pub(super) fn diff_keys(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .id(ids::DIFF_KEYS)
            .absolute()
            .top_0()
            .left_0()
            .size_0()
            .role(Role::List)
            .aria_label(say::panel::changes())
            .on_key_down(cx.listener(|panel, event, window, cx| {
                if panel.diff_key(event, window, cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .test_support()
            .track_focus(self.review.walk.focus())
            .into_any_element()
    }

    fn diff_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let modifiers = event.keystroke.modifiers;
        let takes_back = modifiers.platform
            && modifiers.alt
            && modifiers.number_of_modifiers() == 2
            && event.keystroke.key == "z";
        if modifiers.modified() && !takes_back {
            return false;
        }
        let stops = self.diff_stops();
        self.review.walk.lay(stops, None, true);
        let Some(here) = self.review.walk.here() else {
            return false;
        };
        if takes_back {
            self.takes_the_stop_back(here, window, cx);
            return true;
        }
        let rows = self.review.shelf.rows().clone();
        let page = rows.viewport_bounds().size.height * PAGE;
        match event.keystroke.key.as_str() {
            "escape" => window.dispatch_action(Box::new(FocusComposer), cx),
            "pageup" => rows.scroll_by(-page),
            "pagedown" => rows.scroll_by(page),
            "enter" | "space" if !event.is_held => self.press_stop(here, window, cx),
            "right" if self.is_put_aside(here) => self.press_stop(here, window, cx),
            "e" if !event.is_held => self.edits_the_stop(here, window, cx),
            "left" => {
                if let Stop::Line { file, .. } = here {
                    self.go_to_stop(Stop::Head(file));
                }
            }
            key @ ("up" | "down" | "home" | "end") => {
                if self.review.walk.step(key)
                    && let Some(next) = self.review.walk.here()
                {
                    self.go_to_stop(next);
                }
            }
            _ => return false,
        }
        true
    }

    fn go_to_stop(&mut self, stop: Stop) {
        let rows = self.review.shelf.rows();
        let view = rows.viewport_bounds();
        let seen = rows
            .bounds_for_item(stop.file())
            .is_some_and(|file| file.top() < view.bottom() && file.bottom() > view.top());
        if !seen {
            rows.scroll_to_reveal_item(stop.file());
        }
        self.review.walk.go(stop);
    }

    fn is_put_aside(&self, stop: Stop) -> bool {
        self.stop_file(stop)
            .is_some_and(|(session, path, content)| self.is_viewed(session, &path, content))
    }

    fn stop_file(&self, stop: Stop) -> Option<(ade_core::SessionId, String, u64)> {
        let shelf = &self.review.shelf;
        let (session, shown) = shelf.shown()?;
        let path = shown.path(stop.file())?.to_owned();
        let content = *shelf.contents().get(stop.file())?;
        Some((*session, path, content))
    }

    fn press_stop(&mut self, stop: Stop, window: &mut Window, cx: &mut Context<Self>) {
        let Some((session, path, content)) = self.stop_file(stop) else {
            return;
        };
        match stop {
            Stop::Head(_) => {
                let seen = self.is_viewed(session, &path, content);
                self.set_viewed(session, path, (!seen).then_some(content), cx);
            }
            Stop::Line { file, hunk, at } => {
                if let Some((line, removed)) = self.picked(file, hunk, at) {
                    self.comment_on(session, path, line, removed, window, cx);
                }
            }
        }
    }

    fn edits_the_stop(&mut self, stop: Stop, window: &mut Window, cx: &mut Context<Self>) {
        let (Some((session, path, _)), Stop::Line { file, hunk, at }) =
            (self.stop_file(stop), stop)
        else {
            return;
        };
        if let Some((line, false)) = self.picked(file, hunk, at) {
            self.edits_a_line_at((session, path, line), window, cx);
        }
    }

    fn takes_the_stop_back(&mut self, stop: Stop, window: &mut Window, cx: &mut Context<Self>) {
        let Some((session, Shown::Review(view))) = self.review.shelf.shown() else {
            return;
        };
        let (session, file) = (*session, view.files.get(stop.file()).cloned());
        let Some(file) = file.filter(|file| !file.binary) else {
            return;
        };
        if self.cockpit.read(cx).git_busy(session) {
            return;
        }
        let is_changed = matches!(file.kind, ChangeKind::Modified | ChangeKind::Renamed);
        match stop {
            Stop::Line { hunk, .. } if is_changed => {
                let mut hunks = file.hunks.iter();
                if let Some(hunk) = hunks.position(|known| known.old_start == hunk) {
                    self.act(session, GitAction::RevertHunk { file, hunk }, cx);
                }
            }
            _ => self.confirm_discard(session, file, window, cx),
        }
    }

    fn picked(&self, file: usize, hunk: u32, at: usize) -> Option<(u32, bool)> {
        let (_, Shown::Review(view)) = self.review.shelf.shown()? else {
            return None;
        };
        let hunks = &view.files.get(file)?.hunks;
        let lines = &hunks.iter().find(|known| known.old_start == hunk)?.lines;
        if self.shows_split() {
            let (old, new) = *split_rows(lines).get(at)?;
            return new.and_then(place_of).or_else(|| old.and_then(place_of));
        }
        lines.get(at).and_then(place_of)
    }

    pub(crate) fn is_read_from_the_top(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let session = view.session_of_the_panel();
        let followed = session.and_then(|session| {
            let git = view.git_of(session)?;
            self.sheet_of(session.id, git, cx)
        });
        let focus = match followed {
            Some(_) => self.review.sheet.top(cx),
            None => self.review.walk.focus().clone(),
        };
        window.focus(&focus, cx);
        cx.notify();
    }

    pub(super) fn back_to_the_line(&self, window: &mut Window, cx: &mut App) {
        if window.last_input_was_keyboard() {
            window.focus(self.review.walk.focus(), cx);
        }
    }
}
