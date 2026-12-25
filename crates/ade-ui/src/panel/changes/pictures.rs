use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ade_git::{FileDiff, Stamp, committed_bytes};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, ObjectFit, SharedString, Task, TestSupportExt, div, img};

use crate::carried::{self, Seen, is_a_picture};
use crate::cockpit::GitView;
use crate::format::disk;
use crate::panel::Panel;
use crate::theme::layout;
use crate::tokens::{Type, review, space};
use crate::{fill, ids};

const MOST: usize = 24;
const LARGEST: u64 = 20 * 1024 * 1024;
const LONGEST: u32 = 600;

type Place = (PathBuf, String);

#[derive(Default)]
struct Sides {
    was: Option<Seen>,
    is: Option<Seen>,
}

struct Kept {
    stamp: Option<Stamp>,
    sides: Option<Sides>,
    _looking: Task<()>,
}

#[derive(Default)]
pub(super) struct Pictures(HashMap<Place, Kept>);

fn is_one(file: &FileDiff) -> bool {
    (file.binary || file.too_large) && is_a_picture(Path::new(&file.path))
}

fn look(root: &Path, path: &str, before: &str) -> Sides {
    let was = committed_bytes(root, before, LARGEST);
    let was = was
        .inspect_err(|error| {
            let reason = error.in_short();
            tracing::debug!(%reason, "the earlier picture was not read");
        })
        .ok()
        .flatten();
    let file = root.join(path);
    let is_small = std::fs::metadata(&file).is_ok_and(|known| known.len() <= LARGEST);
    Sides {
        was: was.and_then(|bytes| carried::look_at(bytes, LONGEST)),
        is: is_small
            .then(|| carried::look(&file, LONGEST))
            .flatten()
            .filter(|seen| seen.still.is_some()),
    }
}

fn gives_back(sides: Option<Sides>, cx: &mut App) {
    let sides = sides.into_iter().flat_map(|sides| [sides.was, sides.is]);
    for still in sides.flatten().filter_map(|seen| seen.still) {
        cx.drop_image(still, None);
    }
}

fn told(word: &str, seen: &Seen) -> String {
    let (width, height) = seen.size.unwrap_or_default();
    format!("{word}, {width} × {height}, {}", disk(seen.bytes))
}

fn side(word: &str, seen: &Seen, cx: &App) -> Div {
    let still = seen.still.clone();
    v_flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(space::S2)
        .child(
            h_flex()
                .w_full()
                .h(review::PICTURE)
                .justify_center()
                .bg(fill::card(cx))
                .border(layout::HAIRLINE)
                .border_color(cx.theme().border)
                .children(still.map(|still| {
                    img(still)
                        .max_w_full()
                        .max_h_full()
                        .object_fit(ObjectFit::ScaleDown)
                })),
        )
        .child(
            div()
                .type_note()
                .text_color(fill::idle(cx))
                .child(SharedString::from(told(word, seen))),
        )
}

pub(super) fn pictures(
    panel: &Panel,
    file: &FileDiff,
    root: Option<&Path>,
    cx: &App,
) -> Option<impl IntoElement + use<>> {
    let place = (root?.to_owned(), file.path.clone());
    let kept = panel.review.pictures.0.get(&place)?;
    let sides = kept.sides.as_ref();
    if sides.is_some_and(|sides| sides.was.is_none() && sides.is.is_none()) {
        return None;
    }
    let (was, is) = sides.map_or((None, None), |sides| {
        (sides.was.as_ref(), sides.is.as_ref())
    });
    let word = match was.is_some() {
        true => say::panel::picture_now(),
        false => say::panel::picture_new(),
    };
    let row = h_flex()
        .id(ids::changed_picture(&file.path))
        .w_full()
        .h(review::PICTURE_ROW)
        .items_start()
        .p(space::S5)
        .gap(space::S5)
        .font_family(cx.theme().font_family.clone())
        .children(was.map(|seen| side(say::panel::picture_before(), seen, cx)))
        .children(is.map(|seen| side(word, seen, cx)))
        .test_support();
    Some(row)
}

impl Panel {
    pub(super) fn looks_at_pictures(&mut self, view: &GitView, cx: &Context<Self>) {
        let root = &view.snapshot.root;
        for file in view.files.iter().filter(|file| is_one(file)).take(MOST) {
            let place = (root.clone(), file.path.clone());
            let known = self.review.pictures.0.get(&place);
            if known.is_some_and(|known| known.stamp == file.stamp) {
                continue;
            }
            let before = self.review.pictures.0.remove(&place);
            let (root, path) = place.clone();
            let old = file.old_path.clone().unwrap_or_else(|| path.clone());
            let looked = cx.background_spawn(async move { look(&root, &path, &old) });
            let of = place.clone();
            let looking = cx.spawn(async move |panel, cx| {
                let looked = looked.await;
                panel
                    .update(cx, |panel, cx| {
                        gives_back(before.and_then(|before| before.sides), cx);
                        if let Some(kept) = panel.review.pictures.0.get_mut(&of) {
                            kept.sides = Some(looked);
                        }
                        cx.notify();
                    })
                    .ok();
            });
            let kept = Kept {
                stamp: file.stamp,
                sides: None,
                _looking: looking,
            };
            self.review.pictures.0.insert(place, kept);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carried::Kind;

    #[test]
    fn a_picture_is_told_by_its_size() {
        let seen = Seen {
            kind: Kind::Picture,
            bytes: 41 * 1024,
            size: Some((640, 480)),
            still: None,
            element: None,
        };
        let told = told("Before", &seen);
        assert!(told.starts_with("Before, 640 × 480, "), "{told}");
    }
}
