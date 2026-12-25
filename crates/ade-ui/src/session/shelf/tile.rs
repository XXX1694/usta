use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use ade_core::enclosed;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Corners, Div, ObjectFit, Pixels, RenderImage, SharedString, TextRun, Window,
    canvas, div,
};

use crate::carried::{Kind, Seen, without_lines};
use crate::fill;
use crate::forge::told_by_its_file;
use crate::format::disk;
use crate::motion;
use crate::theme::layout;
use crate::tokens::{Type, face, motion as timing, radius, shelf as shape, space};
use crate::widgets::row_icon;

pub(super) fn short(name: &str) -> String {
    let letters: Vec<char> = name.chars().collect();
    if letters.len() <= shape::LETTERS {
        return name.to_owned();
    }
    let start: String = letters[..shape::LETTERS - shape::ENDING - 1]
        .iter()
        .collect();
    let end: String = letters[letters.len() - shape::ENDING..].iter().collect();
    format!("{}…{}", start.trim_end(), end.trim_start())
}

pub(super) fn name_of(path: &Path) -> String {
    let named = || enclosed::file_name(&path.to_string_lossy()).to_owned();
    told_by_its_file(path).unwrap_or_else(named)
}

pub(super) fn note_of(path: &Path, seen: &Seen) -> String {
    let file = without_lines(path);
    let what = match file.extension() {
        Some(extension) if seen.kind != Kind::Folder => extension.to_string_lossy().to_uppercase(),
        _ => seen.kind.word().to_owned(),
    };
    match (seen.kind, seen.size) {
        (Kind::Folder, _) => what,
        (_, Some((width, height))) => format!("{width} × {height} · {}", disk(seen.bytes)),
        (_, None) => format!("{what} · {}", disk(seen.bytes)),
    }
}

pub(super) fn longest_note(path: &Path) -> String {
    let what = path
        .extension()
        .map(|known| known.to_string_lossy().to_uppercase());
    format!(
        "{} · 88.8 KB",
        what.unwrap_or_else(|| Kind::Folder.word().to_owned())
    )
}

pub(super) fn square(side: Pixels, cx: &App) -> Div {
    div()
        .relative()
        .flex_none()
        .size(side)
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .border_1()
        .border_color(cx.theme().border)
        .overflow_hidden()
}

pub(super) fn signed(sign: impl Into<Icon>, cx: &App) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .text_color(cx.theme().muted_foreground)
        .child(row_icon(sign))
}

pub(super) fn still(image: &Arc<RenderImage>, shown: f32, cx: &App) -> AnyElement {
    let image = Arc::clone(image);
    let picture = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let whole = ObjectFit::Cover.get_bounds(bounds, image.size(0));
            let corners = Corners::all(radius::LG - layout::HAIRLINE);
            let painted = window.paint_image(bounds, whole, corners, image, 0, false);
            if let Err(error) = painted {
                tracing::debug!(%error, "a picture was not painted");
            }
        },
    )
    .size_full();
    if shown >= 1.0 {
        return picture.into_any_element();
    }
    div()
        .relative()
        .size_full()
        .child(signed(IconName::Image, cx).opacity(1.0 - shown))
        .child(div().absolute().inset_0().opacity(shown).child(picture))
        .into_any_element()
}

pub(super) fn developed(since: Instant, window: &Window, cx: &App) -> f32 {
    motion::progress(true, Some(since), timing::DEVELOP, window, cx)
}

fn measured(text: &str, letter: Pixels, window: &Window) -> Pixels {
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color: window.text_style().color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let text = SharedString::from(text.to_owned());
    let line = window.text_system().shape_line(text, letter, &[run], None);
    line.width.ceil()
}

pub(super) fn room_for(words: &(String, String), window: &Window) -> Pixels {
    whole_room_for(words, window).min(shape::NAME.px())
}

pub(super) fn whole_room_for((title, note): &(String, String), window: &Window) -> Pixels {
    let title = measured(title, face::META.px(), window);
    let note = measured(note, face::NOTE.px(), window);
    title.max(note) + space::S2 + space::S4
}

pub(super) fn told((title, note): (String, String), room: Pixels, cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .w(room)
        .flex_none()
        .pl(space::S2)
        .pr(space::S3)
        .justify_center()
        .child(
            div()
                .truncate()
                .type_meta()
                .text_color(theme.foreground)
                .child(SharedString::from(title)),
        )
        .child(
            div()
                .truncate()
                .type_note()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(note)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_keeps_its_ending() {
        assert_eq!(short("cart.js"), "cart.js");
        let long = short("Screenshot 2026-12-20 at 10.15.02.png");
        assert_eq!(long, "Screenshot 202….15.02.png".replace("….", "…"));
        assert!(long.chars().count() <= shape::LETTERS);
        assert_eq!(short(&"ж".repeat(60)).chars().count(), shape::LETTERS);
    }
}
