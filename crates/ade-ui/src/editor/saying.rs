use ade_lsp::Weight;
use gpui_kit::component::input::{EditorState, RopeExt as _};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, ContentMask, Entity, Pixels, Role, SharedString, TestSupportExt, Window, canvas,
    point, size,
};

use super::document::Document;
use crate::tokens::{Type, space};
use crate::{fill, ids};

struct Said {
    words: SharedString,
    weight: Weight,
    row: usize,
    end: usize,
}

fn said(document: &Document, field: &EditorState) -> Option<Said> {
    let text = field.text();
    let row = text.offset_to_point(field.cursor()).row;
    let line = text.line_start_offset(row)..text.line_end_offset(row);
    let mistake = document.mistake_on(line.clone())?;
    let first = mistake.words.lines().next()?;
    Some(Said {
        words: first.to_owned().into(),
        weight: mistake.weight,
        row,
        end: line.end,
    })
}

fn place(field: &EditorState, said: &Said, within: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    let row = field.row_bounds(said.row)?;
    let end = field.range_to_bounds(&(said.end..said.end));
    let left = end.map_or(row.left(), |end| end.right()) + space::S6;
    let room = within.right() - space::S4 - left;
    (room > space::S12).then(|| Bounds::new(point(left, row.top()), size(room, row.size.height)))
}

pub(super) fn saying(
    document: &Document,
    field: &Entity<EditorState>,
    cx: &App,
) -> impl IntoElement + use<> {
    let said = said(document, field.read(cx));
    let field = field.clone();
    canvas(
        move |bounds, window: &mut Window, cx: &mut App| {
            let said = said?;
            let place = place(field.read(cx), &said, bounds)?;
            let ink = match said.weight {
                Weight::Error => cx.theme().danger,
                _ => fill::idle(cx),
            };
            let mut words = h_flex()
                .id(ids::CODE_SAYING)
                .role(Role::Status)
                .aria_label(said.words.clone())
                .size_full()
                .type_note()
                .text_color(ink)
                .child(gpui_kit::div().truncate().child(said.words.clone()))
                .test_support()
                .into_any_element();
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                words.prepaint_as_root(place.origin, place.size.map(Into::into), window, cx);
            });
            Some(words)
        },
        |bounds, words, window, cx| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                if let Some(mut words) = words {
                    words.paint(window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
