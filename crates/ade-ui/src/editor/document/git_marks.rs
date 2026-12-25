use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_files::{Span, Spans, plain};
use ade_git::{LineChange, committed_text, line_changes};
use gpui_kit::component::input::RopeExt as _;
use gpui_kit::{App, AppContext as _, Context, Task, Window};

use super::Document;
use crate::tokens::motion;

#[derive(Default)]
pub(super) struct GitMarks {
    base: Option<Arc<str>>,
    changes: Rc<Vec<LineChange>>,
    lines: usize,
    looked_at: Option<LineChange>,
    seen_there: String,
    _reading: Option<Task<()>>,
    comparing: Option<Task<()>>,
}

fn read(path: PathBuf) -> Option<Arc<str>> {
    let text = committed_text(&path).ok().flatten()?;
    Some(plain(&text).into())
}

fn shifted(change: &LineChange, from: usize, by: isize) -> LineChange {
    let shift = |row: usize| match row >= from {
        true => row.saturating_add_signed(by),
        false => row,
    };
    LineChange {
        old: change.old.clone(),
        new: shift(change.new.start)..shift(change.new.end),
    }
}

impl Document {
    pub fn git_changes(&self) -> &Rc<Vec<LineChange>> {
        &self.git.changes
    }

    pub fn change_looked_at(&self) -> Option<(&LineChange, String)> {
        let (change, base) = (self.git.looked_at.as_ref()?, self.git.base.as_ref()?);
        let lines = base.lines().skip(change.old.start).take(change.old.len());
        Some((change, lines.collect::<Vec<_>>().join("\n")))
    }

    pub fn reads_what_is_committed(&mut self, cx: &mut Context<Self>) {
        let path = self.path().to_owned();
        let read = cx.background_spawn(async move { read(path) });
        self.git._reading = Some(cx.spawn(async move |this, cx| {
            let base = read.await;
            this.update(cx, |this, cx| {
                if this.git.base != base {
                    this.git.base = base;
                    this.compares(Duration::ZERO, cx);
                }
            })
            .ok();
        }));
    }

    pub(super) fn marks_follow(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.field() else {
            return;
        };
        let field = field.read(cx);
        let lines = field.text().lines_len();
        let by = lines.cast_signed() - self.git.lines.cast_signed();
        let row = field.text().offset_to_point(field.cursor()).row;
        self.git.lines = lines;
        if by != 0 && !self.git.changes.is_empty() {
            let from = row.saturating_add_signed(1 - by.max(0));
            let changes = self.git.changes.iter();
            let changes = changes.map(|change| shifted(change, from, by));
            self.git.changes = Rc::new(changes.collect());
            let looked = self.git.looked_at.take();
            self.git.looked_at = looked.map(|change| shifted(&change, from, by));
        }
        self.compares(motion::BASE, cx);
    }

    fn compares(&mut self, pause: Duration, cx: &mut Context<Self>) {
        let (Some(base), true) = (self.git.base.clone(), self.field().is_some()) else {
            self.git.comparing = None;
            self.git.looked_at = None;
            if !self.git.changes.is_empty() {
                self.git.changes = Rc::default();
                cx.notify();
            }
            return;
        };
        self.git.comparing = Some(cx.spawn(async move |this, cx| {
            if !pause.is_zero() {
                cx.background_executor().timer(pause).await;
            }
            let text = this.read_with(cx, |this, cx| Some(this.field()?.read(cx).text().clone()));
            let Some(text) = text.ok().flatten() else {
                return;
            };
            let compared = cx.background_spawn(async move {
                let changes = line_changes(&base, &text.to_string());
                (changes, text)
            });
            let (changes, text) = compared.await;
            this.update(cx, |this, cx| {
                let now = this.field().map(|field| field.read(cx).text().clone());
                if now.as_ref() == Some(&text) {
                    this.has_compared(changes, text.lines_len(), cx);
                }
            })
            .ok();
        }));
    }

    fn has_compared(&mut self, changes: Vec<LineChange>, lines: usize, cx: &mut Context<Self>) {
        self.git.lines = lines;
        let looked_at = self.git.looked_at.take();
        self.git.looked_at = looked_at.and_then(|looked| {
            let mut changes = changes.iter();
            changes.find(|change| change.old == looked.old).cloned()
        });
        self.git.seen_there = self.stands_in_the_mark(cx);
        if *self.git.changes != changes {
            self.git.changes = Rc::new(changes);
        }
        cx.notify();
    }

    pub fn looks_at_the_change(&mut self, change: Option<LineChange>, cx: &mut Context<Self>) {
        self.git.looked_at = change.filter(|change| self.git.looked_at.as_ref() != Some(change));
        self.git.seen_there = self.stands_in_the_mark(cx);
        cx.notify();
    }

    fn stands_in_the_mark(&self, cx: &App) -> String {
        let rows = self.git.looked_at.as_ref().map(|change| change.new.clone());
        let (Some(rows), Some(field)) = (rows, self.field()) else {
            return String::new();
        };
        let text = field.read(cx).text();
        let last = rows.end.min(text.lines_len());
        let lines = (rows.start..last).map(|row| text.slice_line(row).to_string());
        lines.collect::<Vec<_>>().join("\n")
    }

    pub fn puts_back_what_is_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.field().map(|field| field.read(cx)) else {
            return;
        };
        let row = field.text().offset_to_point(field.cursor()).row;
        let is_here = |change: &&LineChange| match change.new.is_empty() {
            true => [row, row + 1].contains(&change.new.start),
            false => change.new.contains(&row),
        };
        let Some(here) = self.git.changes.iter().find(is_here).cloned() else {
            return;
        };
        self.git.looked_at = Some(here);
        self.git.seen_there = self.stands_in_the_mark(cx);
        self.puts_the_change_back(window, cx);
    }

    pub fn puts_the_change_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.stands_in_the_mark(cx) != self.git.seen_there {
            return self.compares(Duration::ZERO, cx);
        }
        let Some((change, was)) = self.change_looked_at() else {
            return;
        };
        let (Some(field), rows) = (self.field(), change.new.clone()) else {
            return;
        };
        let has_lines = !change.old.is_empty();
        let text = field.read(cx).text().clone();
        let is_the_end = rows.end >= text.lines_len();
        let end = match is_the_end {
            true => text.len(),
            false => text.line_start_offset(rows.end),
        };
        let start = match rows.start >= text.lines_len() {
            true => text.len(),
            false => text.line_start_offset(rows.start),
        };
        let ends_open = is_the_end && !text.to_string().ends_with('\n');
        let new = match (has_lines, ends_open) {
            (false, _) => String::new(),
            (true, false) => format!("{was}\n"),
            (true, true) if start == text.len() => format!("\n{was}"),
            (true, true) => was,
        };
        let edits = Spans::new(
            vec![Span {
                old: start..end,
                new,
            }],
            &text.to_string(),
        );
        self.git.looked_at = None;
        if let Ok(edits) = edits {
            self.brings(&edits, window, cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_below_a_new_line_go_down_and_the_others_stay() {
        let change = |start: usize, end: usize| LineChange {
            old: 0..1,
            new: start..end,
        };
        assert_eq!(shifted(&change(2, 3), 5, 1), change(2, 3));
        assert_eq!(shifted(&change(5, 6), 5, 1), change(6, 7));
        assert_eq!(shifted(&change(4, 7), 5, 2), change(4, 9));
        assert_eq!(shifted(&change(8, 8), 5, -2), change(6, 6));
    }
}
