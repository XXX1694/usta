use ade_core::SessionId;
use ade_git::{DiffLine, FileDiff, Hunk, LineKind};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Hsla, SharedString, Stateful, StyledText, TestSupportExt, div,
    transparent_black,
};

use super::comment::{comment_box, targeted};
use crate::code::{DIFF_TINT, Gutter, line_number, line_spans, painted, shifted, text_color};
use crate::ids;
use crate::panel::Panel;
use crate::syntax::{Lang, Token};
use crate::tokens::size;

const TAB: &str = "    ";
const SIGN_WIDTH: usize = 2;

fn sides(kind: LineKind, cx: &Context<Panel>) -> (Hsla, Option<Hsla>) {
    let theme = cx.theme();
    match kind {
        LineKind::Added => (theme.success, Some(theme.success.opacity(DIFF_TINT))),
        LineKind::Removed => (theme.danger, Some(theme.danger.opacity(DIFF_TINT))),
        LineKind::Context => (transparent_black(), None),
    }
}

fn number(line: Option<u32>, gutter: Gutter, cx: &Context<Panel>) -> Div {
    line_number(line, gutter.width, cx)
}

fn text_of(line: &DiffLine, lang: Option<Lang>) -> StyledText {
    let (sign, mark) = match line.kind {
        LineKind::Added => ('+', Some(Token::Added)),
        LineKind::Removed => ('-', Some(Token::Removed)),
        LineKind::Context => (' ', None),
    };
    painted((lang, sign), &line.text, || {
        let body = line.text.replace('\t', TAB);
        let mut spans = shifted(line_spans(lang, &body), SIGN_WIDTH);
        spans.extend(mark.map(|mark| (0..1, mark)));
        spans.sort_by_key(|(range, _)| range.start);
        (SharedString::from(format!("{sign} {body}")), spans)
    })
}

fn code(line: Option<&DiffLine>, lang: Option<Lang>, cx: &Context<Panel>) -> Div {
    let cell = div().flex_1().min_w_0().border_l(size::STRIPE);
    match line {
        Some(line) => {
            let (stripe, tint) = sides(line.kind, cx);
            cell.border_color(stripe)
                .when_some(tint, |cell, tint| cell.bg(tint))
                .text_color(text_color())
                .child(text_of(line, lang))
        }
        None => cell.border_color(transparent_black()).bg(cx.theme().muted),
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
    let hover = crate::fill::hover(cx);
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
    pub(super) gutter: Gutter,
}

impl Shown<'_> {
    fn lang(&self) -> Option<Lang> {
        Lang::of_path(&self.file.path)
    }

    fn row(&self, at: usize) -> Stateful<Div> {
        h_flex()
            .id(ids::diff_line(&self.file.path, self.hunk.old_start, at))
            .items_start()
    }

    fn commented(
        &self,
        row: Stateful<Div>,
        lines: &[Option<&DiffLine>],
        cx: &Context<Panel>,
    ) -> AnyElement {
        commented(row, self.panel, self.session, &self.file.path, lines, cx)
    }

    pub(super) fn unified_row(
        &self,
        at: usize,
        line: &DiffLine,
        cx: &Context<Panel>,
    ) -> AnyElement {
        let row = self
            .row(at)
            .when(self.gutter.old, |row| {
                row.child(number(line.old_line, self.gutter, cx))
            })
            .when(self.gutter.new, |row| {
                row.child(number(line.new_line, self.gutter, cx))
            })
            .child(code(Some(line), self.lang(), cx));
        self.commented(row, &[Some(line)], cx)
    }

    pub(super) fn split_row(
        &self,
        at: usize,
        old: Option<&DiffLine>,
        new: Option<&DiffLine>,
        cx: &Context<Panel>,
    ) -> AnyElement {
        let row = self
            .row(at)
            .child(number(old.and_then(|line| line.old_line), self.gutter, cx))
            .child(code(old, self.lang(), cx))
            .child(number(new.and_then(|line| line.new_line), self.gutter, cx))
            .child(code(new, self.lang(), cx));
        self.commented(row, &[old, new], cx)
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
