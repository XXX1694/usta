use std::path::{Path, PathBuf};
use std::rc::Rc;

use ade_core::{EventId, SessionId, enclosed as text};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Role, TestSupportExt, Window, div};

use super::album::Face;
use super::tile::{developed, name_of, note_of, room_for, short, signed, square, still, told};
use super::{SessionView, large};
use crate::carried::{Kind, Seen, is_a_picture, is_an_element, without_lines};
use crate::glass::{name_and_kind_of_an_element, name_of_an_element};
use crate::ids;
use crate::tokens::{radius, shelf as shape, size, space};

impl SessionView {
    pub(in crate::session) fn looks_at_what_waits(
        &mut self,
        session: SessionId,
        cx: &mut Context<Self>,
    ) {
        let waiting = self.queue.pending.get(&session).into_iter().flatten();
        let files = waiting.filter_map(|queued| {
            let files = text::opened(&queued.text).files;
            let first = files.first().map(PathBuf::from);
            first.filter(|first| first.is_absolute())
        });
        let files: Vec<PathBuf> = files.collect();
        for file in files {
            self.look_at(&file, cx);
        }
    }

    pub(in crate::session) fn names_what_is_enclosed(&self, message: &str) -> Option<String> {
        let files = text::opened(message).files;
        let (first, others) = files.split_first()?;
        let first = Path::new(first);
        let element = match self.shelf.album.face(first) {
            Some(Face::Here(seen, _)) => seen.element.as_ref(),
            _ => None,
        };
        let named = element.map_or_else(|| short(&name_of(first)), name_and_kind_of_an_element);
        Some(match others.len() {
            0 => named,
            more => say::roles::and_more(named, more),
        })
    }
}

pub(in crate::session) fn enclosed_files(
    view: &SessionView,
    prompt: EventId,
    files: &[PathBuf],
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let all: Rc<[PathBuf]> = files.into();
    let drawn = |(at, path): (usize, &PathBuf)| {
        let face = view.shelf.album.face(path);
        let name = name_of(path);
        let (files, opened) = (all.clone(), path.clone());
        let is_small = is_an_element(path);
        let (is_large, body) = match face {
            _ if is_small => (false, plain(path, face, window, cx)),
            Some(Face::Here(seen, since)) if is_seen(seen) => {
                (true, picture(seen, developed(*since, window, cx), cx))
            }
            Some(Face::Looking(_)) | None if Kind::of(path) == Kind::Picture => {
                (true, square(shape::PICTURE, cx).into_any_element())
            }
            _ => (false, plain(path, face, window, cx)),
        };
        let is_picture = is_a_picture(path);
        let has_lines = without_lines(path) != *path;
        let tile = div()
            .id(ids::enclosed(prompt, at))
            .rounded(radius::LG)
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(name)
            .when(!is_picture && !has_lines, |tile| {
                tile.tooltip(|window, cx| {
                    Tooltip::new(say::common::show_in_finder()).build(window, cx)
                })
            })
            .on_click(move |_, window, cx| large::open(&files, &opened, window, cx))
            .child(body)
            .test_support();
        (is_large, tile.into_any_element())
    };
    let (pictures, others): (Vec<_>, Vec<_>) = files
        .iter()
        .enumerate()
        .map(drawn)
        .partition(|(is_large, _)| *is_large);
    let rows = [pictures, others].into_iter().filter(|row| !row.is_empty());
    v_flex()
        .w_full()
        .gap(space::S2)
        .children(rows.map(|row| {
            h_flex()
                .w_full()
                .flex_wrap()
                .gap(space::S2)
                .children(row.into_iter().map(|(_, tile)| tile))
        }))
        .into_any_element()
}

fn picture(seen: &Seen, shown: f32, cx: &App) -> AnyElement {
    let (width, height) = seen.size.unwrap_or((1, 1));
    let wide = shape::PICTURE * (width as f32 / height.max(1) as f32);
    let image = seen.still.as_ref();
    square(shape::PICTURE, cx)
        .w(wide.clamp(shape::NARROWEST, shape::WIDEST))
        .children(image.map(|image| still(image, shown, cx)))
        .into_any_element()
}

fn is_seen(seen: &Seen) -> bool {
    seen.kind == Kind::Picture && seen.still.is_some()
}

fn plain(path: &Path, face: Option<&Face>, window: &Window, cx: &App) -> AnyElement {
    let (inside, note) = match face {
        Some(Face::Here(seen, since)) => {
            let inside = match &seen.still {
                Some(image) => still(image, developed(*since, window, cx), cx),
                None => signed(seen.kind.icon(), cx).into_any_element(),
            };
            if let Some(element) = &seen.element {
                let (name, note) = name_of_an_element(element);
                return row(inside, (short(&name), note), window, cx);
            }
            (inside, note_of(path, seen))
        }
        Some(Face::Gone) => {
            let sign = match Kind::of(path) {
                Kind::Picture => IconName::ImageOff,
                kind => kind.icon(),
            };
            (
                signed(sign, cx).into_any_element(),
                say::session::not_there_any_more().to_owned(),
            )
        }
        _ => {
            let kind = Kind::of(path);
            (
                signed(kind.icon(), cx).into_any_element(),
                kind.word().to_owned(),
            )
        }
    };
    row(inside, (short(&name_of(path)), note), window, cx)
}

fn row(inside: AnyElement, words: (String, String), window: &Window, cx: &App) -> AnyElement {
    let room = room_for(&words, window);
    h_flex()
        .h(size::ROW_TWO)
        .child(square(shape::SMALL, cx).child(inside))
        .child(told(words, room, cx))
        .into_any_element()
}
