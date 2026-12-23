use ade_core::SessionId;
use ade_git::{DiffLine, FileDiff, Hunk, LineKind};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Pixels, Stateful, TestSupportExt, div, transparent_black,
};

use super::comment::{comment_box, targeted};
use super::walk::Stop;
use crate::code::{Numbering, Side, diff_cell, source_text};
use crate::fill;
use crate::ids;
use crate::panel::Panel;
use crate::syntax::Lang;
use crate::tokens::{inner_ring, size};

pub(crate) fn side_of(kind: LineKind) -> Side {
    match kind {
        LineKind::Context => Side::Same,
        LineKind::Added => Side::Added,
        LineKind::Removed => Side::Removed,
    }
}

pub(super) fn place_of(line: &DiffLine) -> Option<(u32, bool)> {
    match line.kind {
        LineKind::Removed => line.old_line.map(|old| (old, true)),
        LineKind::Added | LineKind::Context => line.new_line.map(|new| (new, false)),
    }
}

fn commented(
    row: Stateful<Div>,
    panel: &Panel,
    session: SessionId,
    path: &str,
    lines: &[Option<&DiffLine>],
    cx: &Context<Panel>,
) -> AnyElement {
    let open = lines
        .iter()
        .flatten()
        .any(|line| targeted(panel, session, path, line));
    let picked = lines.iter().rev().flatten().find_map(|line| place_of(line));
    let path = path.to_owned();
    let hover = fill::hover(cx);
    let row = row
        .w_full()
        .cursor_pointer()
        .hover(move |row| row.bg(hover))
        .on_click(cx.listener(move |this, _, window, cx| {
            if let Some((line, removed)) = picked {
                this.comment_on(session, path.clone(), line, removed, window, cx);
            }
        }))
        .test_support();
    if open {
        v_flex()
            .w_full()
            .child(row)
            .child(comment_box(panel, None, cx))
            .into_any_element()
    } else {
        row.into_any_element()
    }
}

pub(super) struct Shown<'a> {
    pub(super) panel: &'a Panel,
    pub(super) session: SessionId,
    pub(super) file: &'a FileDiff,
    pub(super) hunk: &'a Hunk,
    pub(super) place: usize,
    pub(super) lang: Option<Lang>,
    pub(super) gutter: Pixels,
    pub(super) numbering: Numbering,
}

impl Shown<'_> {
    fn cell(&self, line: &DiffLine, number: Option<u32>, cx: &Context<Panel>) -> Div {
        let text = source_text(&line.text, self.lang);
        diff_cell(side_of(line.kind), number, Some(self.gutter), text, cx)
    }

    fn half(
        &self,
        line: Option<&DiffLine>,
        number: fn(&DiffLine) -> Option<u32>,
        cx: &Context<Panel>,
    ) -> Div {
        match line {
            Some(line) => self.cell(line, number(line), cx),
            None => div()
                .border_l(size::STRIPE)
                .border_color(transparent_black())
                .bg(fill::card(cx)),
        }
        .flex_1()
        .min_w_0()
    }

    fn commented(
        &self,
        at: usize,
        row: Div,
        lines: &[Option<&DiffLine>],
        cx: &Context<Panel>,
    ) -> AnyElement {
        let stop = Stop::Line {
            file: self.place,
            hunk: self.hunk.old_start,
            at,
        };
        let ring = inner_ring(cx.theme().ring);
        let row = row
            .id(ids::diff_line(&self.file.path, self.hunk.old_start, at))
            .relative()
            .when(self.panel.is_lit(stop), |row| row.shadow(ring))
            .children(self.panel.sighted(stop));
        commented(row, self.panel, self.session, &self.file.path, lines, cx)
    }

    pub(super) fn unified_row(
        &self,
        at: usize,
        line: &DiffLine,
        cx: &Context<Panel>,
    ) -> AnyElement {
        let number = self.numbering.number(line.old_line, line.new_line);
        let row = self.cell(line, number, cx);
        self.commented(at, row, &[Some(line)], cx)
    }

    pub(super) fn split_row(
        &self,
        at: usize,
        old: Option<&DiffLine>,
        new: Option<&DiffLine>,
        cx: &Context<Panel>,
    ) -> AnyElement {
        let line = cx.theme().border;
        let changed = new.is_some_and(|line| line.kind == LineKind::Added);
        let row = h_flex()
            .items_stretch()
            .child(self.half(old, |line| line.old_line, cx))
            .child(
                self.half(new, |line| line.new_line, cx)
                    .when(!changed, |half| half.border_color(line)),
            );
        self.commented(at, row, &[old, new], cx)
    }
}

type Pair<'a> = (Option<&'a DiffLine>, Option<&'a DiffLine>);

fn paired<'a>(removed: &mut Vec<&'a DiffLine>, added: &mut Vec<&'a DiffLine>) -> Vec<Pair<'a>> {
    let rows = (0..removed.len().max(added.len()))
        .map(|at| (removed.get(at).copied(), added.get(at).copied()))
        .collect();
    removed.clear();
    added.clear();
    rows
}

pub(super) fn split_rows(lines: &[DiffLine]) -> Vec<Pair<'_>> {
    let mut rows = Vec::new();
    let mut removed: Vec<&DiffLine> = Vec::new();
    let mut added: Vec<&DiffLine> = Vec::new();
    for line in lines {
        match line.kind {
            LineKind::Removed if added.is_empty() => removed.push(line),
            LineKind::Removed => {
                rows.extend(paired(&mut removed, &mut added));
                removed.push(line);
            }
            LineKind::Added => added.push(line),
            LineKind::Context => {
                rows.extend(paired(&mut removed, &mut added));
                rows.push((Some(line), Some(line)));
            }
        }
    }
    rows.extend(paired(&mut removed, &mut added));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(kind: LineKind, old: Option<u32>, new: Option<u32>, text: &str) -> DiffLine {
        DiffLine {
            kind,
            old_line: old,
            new_line: new,
            text: text.to_owned(),
            missing_newline: false,
        }
    }

    #[test]
    fn removed_and_added_lines_sit_side_by_side() {
        let lines = [
            line(LineKind::Context, Some(1), Some(1), "a"),
            line(LineKind::Removed, Some(2), None, "b"),
            line(LineKind::Removed, Some(3), None, "c"),
            line(LineKind::Added, None, Some(2), "B"),
            line(LineKind::Context, Some(4), Some(3), "d"),
            line(LineKind::Added, None, Some(4), "e"),
        ];
        let texts: Vec<(Option<&str>, Option<&str>)> = split_rows(&lines)
            .into_iter()
            .map(|(old, new)| {
                (
                    old.map(|line| line.text.as_str()),
                    new.map(|line| line.text.as_str()),
                )
            })
            .collect();
        assert_eq!(
            texts,
            [
                (Some("a"), Some("a")),
                (Some("b"), Some("B")),
                (Some("c"), None),
                (Some("d"), Some("d")),
                (None, Some("e")),
            ]
        );
    }
}
