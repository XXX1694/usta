use std::ops::Range;
use std::path::Path;
use std::rc::Rc;

use ade_git::LineChange;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::EditorState;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Entity, Hsla, PathBuilder, Pixels, TestSupportExt,
    Window, canvas, div, fill, point, size,
};

use super::document::Document;
use super::glow::bounds_of;
use crate::tokens::gutter as token;
use crate::{fill as roles, ids};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    New,
    Changed,
    Removed,
}

fn kind_of(change: &LineChange) -> Kind {
    match (change.old.is_empty(), change.new.is_empty()) {
        (true, _) => Kind::New,
        (false, true) => Kind::Removed,
        (false, false) => Kind::Changed,
    }
}

fn told(kind: Kind) -> &'static str {
    match kind {
        Kind::New => say::code::new_lines(),
        Kind::Changed => say::code::changed_lines(),
        Kind::Removed => say::code::removed_lines(),
    }
}

pub(super) fn seen_rows(field: &EditorState) -> Range<usize> {
    let rows = field.visible_row_range().unwrap_or_default();
    let map = field.display_map();
    let line = |row: usize| map.display_row_to_buffer_line(row);
    line(rows.start)..line(rows.end.saturating_sub(1)) + 1
}

fn overlap(one: &Range<usize>, other: &Range<usize>) -> Range<usize> {
    one.start.max(other.start)..one.end.min(other.end)
}

fn place_of(field: &EditorState, change: &LineChange) -> Option<Bounds<Pixels>> {
    let seen = seen_rows(field);
    if !change.new.is_empty() {
        let rows = overlap(&change.new, &seen);
        return match rows.is_empty() {
            true => None,
            false => bounds_of(field, rows),
        };
    }
    let row = change.new.start;
    let below = field.row_bounds(row).map(|row| (row, row.top()));
    let edge = below.or_else(|| {
        let above = field.row_bounds(row.checked_sub(1)?)?;
        Some((above, above.bottom()))
    });
    let (row, top) = edge?;
    let tooth = size(row.size.width, token::TOOTH * 2.);
    Some(Bounds::new(point(row.left(), top - token::TOOTH), tooth))
}

fn paint(kind: Kind, bounds: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
    match kind {
        Kind::New => {
            let bar = Bounds::new(bounds.origin, size(token::BAR, bounds.size.height));
            window.paint_quad(fill(bar, ink));
        }
        Kind::Changed => {
            let mut top = bounds.top();
            while top < bounds.bottom() {
                let height = token::DASH.min(bounds.bottom() - top);
                let dash = Bounds::new(point(bounds.left(), top), size(token::BAR, height));
                window.paint_quad(fill(dash, ink));
                top += token::DASH + token::GAP;
            }
        }
        Kind::Removed => {
            let mut tooth = PathBuilder::fill();
            tooth.move_to(bounds.origin);
            tooth.line_to(point(bounds.left() + token::TOOTH, bounds.center().y));
            tooth.line_to(point(bounds.left(), bounds.bottom()));
            tooth.close();
            if let Ok(tooth) = tooth.build() {
                window.paint_path(tooth, ink);
            }
        }
    }
}

fn mark(document: &Entity<Document>, change: &LineChange, path: &Path, cx: &App) -> AnyElement {
    let kind = kind_of(change);
    let ink = match kind {
        Kind::New => cx.theme().success,
        Kind::Changed => roles::idle(cx),
        Kind::Removed => cx.theme().danger,
    };
    let (document, change) = (document.clone(), change.clone());
    div()
        .id(ids::code_change(path, change.old.start, change.new.start))
        .size_full()
        .cursor_pointer()
        .aria_label(told(kind))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| paint(kind, bounds, ink, window),
            )
            .size_full(),
        )
        .on_click(move |_, _, cx| {
            let change = Some(change.clone());
            document.update(cx, |document, cx| document.looks_at_the_change(change, cx));
        })
        .test_support()
        .into_any_element()
}

pub(super) fn gutter(
    document: &Entity<Document>,
    field: &Entity<EditorState>,
    cx: &App,
) -> impl IntoElement + use<> {
    let read = document.read(cx);
    let changes = Rc::clone(read.git_changes());
    let path = read.path().to_owned();
    let (document, field) = (document.clone(), field.clone());
    canvas(
        move |bounds, window: &mut Window, cx: &mut App| {
            let state = field.read(cx);
            let Some(origin) = state.text_origin_offset() else {
                return Vec::new();
            };
            let left = origin - token::FROM_TEXT;
            let seen: Vec<(Bounds<Pixels>, LineChange)> = changes
                .iter()
                .filter_map(|change| Some((place_of(state, change)?, change.clone())))
                .collect();
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                let marks = seen.into_iter().map(|(place, change)| {
                    let mut mark = mark(&document, &change, &path, cx);
                    let at = point(place.left() + left, place.top());
                    let room = size(token::REACH, place.size.height);
                    mark.prepaint_as_root(at, room.map(Into::into), window, cx);
                    mark
                });
                marks.collect::<Vec<_>>()
            })
        },
        |bounds, marks, window, cx| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                for mut mark in marks {
                    mark.paint(window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_has_a_form_of_its_own() {
        let change = |old: Range<usize>, new: Range<usize>| kind_of(&LineChange { old, new });
        assert_eq!(change(3..3, 3..5), Kind::New);
        assert_eq!(change(3..4, 3..5), Kind::Changed);
        assert_eq!(change(3..4, 3..3), Kind::Removed);
        assert_eq!(overlap(&(2..9), &(5..20)), 5..9);
        assert!(overlap(&(2..4), &(5..20)).is_empty());
    }
}
