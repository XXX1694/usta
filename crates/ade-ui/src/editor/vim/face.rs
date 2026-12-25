use ade_vim::Mode;
use ade_words as say;
use gpui_kit::component::input::EditorState;
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Focusable as _, Window, canvas, fill as quad};

use crate::editor::page::CodePage;
use crate::fill;

pub(in crate::editor) fn told_mode(page: &CodePage) -> Option<String> {
    let (mode, typed) = page.mode_of_vim()?;
    let mode = match mode {
        Mode::Normal => say::vim::normal(),
        Mode::Insert => say::vim::insert(),
        Mode::Visual => say::vim::visual(),
        Mode::VisualLines => say::vim::visual_lines(),
    };
    Some(match typed.is_empty() {
        true => mode.to_owned(),
        false => format!("{typed}  {mode}"),
    })
}

pub(in crate::editor) fn block(
    page: &CodePage,
    field: &Entity<EditorState>,
    cx: &App,
) -> Option<impl IntoElement + use<>> {
    let (mode, _) = page.mode_of_vim()?;
    let is_shown = mode != Mode::Insert && page.front()?.read(cx).field() == Some(field);
    let field = is_shown.then(|| field.clone())?;
    let pilot = page.pilot.as_ref()?;
    let (head, left) = (pilot.vim.head(), pilot.left.clone());
    let drawn = canvas(
        |_, _, _| (),
        move |_, (), window: &mut Window, cx: &mut App| {
            let read = field.read(cx);
            let is_still = left.as_ref().is_some_and(|left| left.is_still(read));
            let is_as_it_was = is_still && read.text().is_char_boundary(head);
            let at = match is_as_it_was {
                true => head,
                false => read.cursor(),
            };
            let letter = read.text().slice(at..).chars().next();
            let end = at + letter.map_or(0, char::len_utf8);
            let is_seen = read.focus_handle(cx).is_focused(window);
            let Some(letter) = read.range_to_bounds(&(at..end)).filter(|_| is_seen) else {
                return;
            };
            window.paint_quad(quad(letter, fill::found_here(cx)));
        },
    );
    Some(drawn.absolute().size_full())
}
