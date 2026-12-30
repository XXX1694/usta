use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::SessionId;
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, TestSupportExt, div};

use super::head::file_place;
use super::shown::Shown;
use crate::cockpit::GitView;
use crate::figures;
use crate::ids;
use crate::motion::{left, now};
use crate::panel::Panel;
use crate::tokens::motion::{LEAVES, WORDS_GO, WORDS_WAIT};
use crate::tokens::{size, space};

#[derive(Clone)]
struct Going {
    path: String,
    added: u32,
    removed: u32,
    top: Pixels,
    height: Pixels,
}

#[derive(Clone, Default)]
struct Left {
    head: Pixels,
    room: Pixels,
    files: Vec<Going>,
}

pub(super) struct Parting {
    session: SessionId,
    view: Arc<GitView>,
    since: Option<Instant>,
    left: Option<Left>,
}

impl Parting {
    fn passed(&self, now: Instant) -> Option<Duration> {
        now.checked_duration_since(self.since?)
    }

    pub(super) fn has_begun(&self) -> bool {
        self.left.is_some()
    }
}

fn was_committed(before: &GitView, view: &GitView) -> bool {
    let is_another = before.snapshot.head != view.snapshot.head;
    !before.files.is_empty() && view.files.is_empty() && is_another
}

fn gone_after(passed: Duration) -> f32 {
    left(passed.saturating_sub(WORDS_GO))
}

fn ink_after(passed: Duration) -> f32 {
    let rest = LEAVES.saturating_sub(passed).as_secs_f32();
    (rest / (LEAVES - WORDS_WAIT).as_secs_f32()).min(1.0)
}

impl Panel {
    pub(super) fn what_stands(
        &mut self,
        session: SessionId,
        view: Arc<GitView>,
        cx: &App,
    ) -> Arc<GitView> {
        let at = now(cx);
        let before = self.review.stood.replace((session, Arc::clone(&view)));
        let before = before.filter(|(known, _)| *known == session);
        let is_going = |it: &Parting| it.session == session && view.files.is_empty();
        let going = self.review.parting.take().filter(is_going);
        let begins = || {
            let (_, before) = before.filter(|(_, before)| was_committed(before, &view))?;
            Some(Parting {
                session,
                view: before,
                since: None,
                left: None,
            })
        };
        let Some(mut parting) = going.or_else(begins).filter(|_| !cx.reduce_motion()) else {
            return view;
        };
        parting.since = parting.since.or_else(|| self.committed_at(session, at));
        let Some(passed) = parting.passed(at) else {
            let stands = Arc::clone(&parting.view);
            self.review.parting = Some(parting);
            return stands;
        };
        if passed < LEAVES {
            let left = parting.left.take().unwrap_or_else(|| self.files_in_sight());
            parting.left = Some(left);
            self.review.parting = Some(parting);
        }
        view
    }

    fn fading(&self, cx: &App) -> Option<&Parting> {
        let parting = self.review.parting.as_ref();
        parting.filter(|it| it.passed(now(cx)).is_some_and(|it| it < WORDS_GO))
    }

    pub(super) fn fades(&self, cx: &App) -> bool {
        self.fading(cx).is_some()
    }

    pub(super) fn what_is_listed(&self, view: &Arc<GitView>, cx: &App) -> Arc<GitView> {
        let fading = self.fading(cx);
        Arc::clone(fading.map_or(view, |parting| &parting.view))
    }

    fn files_in_sight(&self) -> Left {
        let shelf = &self.review.shelf;
        let Some((_, Shown::Review(view))) = shelf.shown() else {
            return Left::default();
        };
        let page = shelf.rows().viewport_bounds();
        let top = shelf.rows().logical_scroll_top();
        let opening = self.height_of_the_opening();
        let is_at_the_first = top.item_ix == 0;
        let hidden = top.offset_in_item;
        let head = match is_at_the_first {
            true => (opening - hidden).max(Pixels::ZERO),
            false => Pixels::ZERO,
        };
        let over = self.height_over_the_files();
        let index = self.height_of_the_index();
        let is_listed =
            is_at_the_first && index > Pixels::ZERO && opening + index - hidden > size::ROW_SM;
        let going = |at: usize, top: Pixels, height: Pixels| {
            let file = view.files.get(at)?;
            Some(Going {
                path: file.path.clone(),
                added: file.added,
                removed: file.removed,
                top,
                height,
            })
        };
        let all = 0..view.files.len();
        let mut files: Vec<Going> = match is_listed {
            true => all
                .filter_map(|at| {
                    let top = self.place_in_the_index(at)? + opening - hidden;
                    going(at, top, size::ROW_SM.px())
                })
                .collect(),
            false => all
                .filter_map(|at| {
                    let file = shelf.rows().bounds_for_item(at)?;
                    let above = if at == 0 { over } else { Pixels::ZERO };
                    let top = (file.top() - page.top() + above).max(Pixels::ZERO);
                    going(at, top, size::ROW_XL.px())
                })
                .collect(),
        };
        if !is_listed {
            for at in (1..files.len()).rev() {
                let next_top = files[at].top;
                let prev = &mut files[at - 1];
                prev.top = prev.top.min(next_top - prev.height);
            }
        }
        let room = page.size.height;
        let is_seen = |file: &Going| file.top < room && file.top + file.height > head;
        Left {
            head,
            room,
            files: files.into_iter().filter(is_seen).collect(),
        }
    }

    pub(super) fn what_leaves(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let parting = self.review.parting.as_ref();
        let Some((parting, passed)) = parting.and_then(|it| Some((it, it.passed(now(cx))?))) else {
            return Vec::new();
        };
        let Some(Left { head, room, files }) = &parting.left else {
            return Vec::new();
        };
        let mut layers = Vec::new();
        if passed < WORDS_GO {
            let gone = passed.as_secs_f32() / WORDS_GO.as_secs_f32();
            let list = div()
                .absolute()
                .left_0()
                .w_full()
                .top(-*head)
                .h(*room)
                .opacity(1.0 - gone)
                .child(super::file_rows(self, cx));
            let clip = div()
                .absolute()
                .left_0()
                .right_0()
                .top(*head)
                .bottom_0()
                .overflow_hidden();
            layers.push(clip.child(list).into_any_element());
        }
        let (gone, ink) = (gone_after(passed), ink_after(passed));
        let begins = files.iter().map(|file| file.top);
        let begins = begins.reduce(Pixels::min).unwrap_or(*room);
        let down = (*room - begins) * gone;
        layers.extend(files.iter().map(|file| {
            let figures = ids::leaving_file(&format!("{}/figures", file.path));
            h_flex()
                .absolute()
                .left_0()
                .w_full()
                .top(file.top + down)
                .h(file.height)
                .px(space::S5)
                .gap(space::S3)
                .opacity(ink)
                .child(
                    file_place(ids::leaving_file(&file.path), &file.path, false, cx).test_support(),
                )
                .child(figures::stat(&figures, file.added, file.removed, cx))
                .into_any_element()
        }));
        layers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_are_seen_on_their_way_and_gone_at_its_end() {
        assert_eq!(gone_after(WORDS_GO), 0.0, "the lines go first");
        assert!(gone_after(LEAVES) > 0.99);
        assert_eq!(ink_after(Duration::ZERO), 1.0);
        assert_eq!(ink_after(WORDS_WAIT), 1.0);
        assert!(ink_after(LEAVES / 2) < 1.0);
        assert_eq!(ink_after(LEAVES), 0.0);
    }
}
