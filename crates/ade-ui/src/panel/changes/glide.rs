use std::collections::HashMap;
use std::time::{Duration, Instant};

use ade_core::SessionId;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Hsla, ListOffset, Pixels, div, px};

use crate::fill;
use crate::motion::{Edge, now, opened, turned_at};
use crate::panel::Panel;
use crate::tokens::motion::{FAST, FOUND, LEAVES, OPENS};
use crate::tokens::size;

const FAR: f32 = 2.0;

type Place = (SessionId, String);

struct Glide {
    to: usize,
    whole: f32,
    gone: f32,
    since: Instant,
    stands: ListOffset,
}

struct Fold {
    is_open: bool,
    since: Instant,
    room: Pixels,
}

impl Fold {
    fn rests(&self) -> Duration {
        if self.is_open { OPENS } else { LEAVES }
    }
}

#[derive(Default)]
pub(super) struct Glides {
    glide: Option<Glide>,
    found: Option<(Place, Instant)>,
    folds: HashMap<Place, Fold>,
}

impl Glides {
    pub(super) fn moves(&self, cx: &App) -> bool {
        let now = now(cx);
        let passed = |since: Instant| now.saturating_duration_since(since);
        let fades = |(_, at): &(Place, Instant)| (FOUND..FOUND + FAST).contains(&passed(*at));
        let folds = self
            .folds
            .values()
            .any(|fold| passed(fold.since) < fold.rests());
        !cx.reduce_motion()
            && (self.glide.is_some() || self.found.as_ref().is_some_and(fades) || folds)
    }

    pub(super) fn stands_still(&mut self) {
        *self = Self::default();
    }

    pub(super) fn fold_mark(&self, session: SessionId, path: &str, now: Instant) -> u128 {
        let fold = self.folds.get(&(session, path.to_owned()));
        let passed = fold.map(|fold| now.saturating_duration_since(fold.since));
        passed.map_or(0, |passed| 1 + passed.min(OPENS).as_millis())
    }
}

impl Panel {
    pub(super) fn lead_to_a_file(&mut self, at: usize, cx: &mut Context<Self>) {
        let shelf = &self.review.shelf;
        let rows = shelf.rows();
        let page = rows.viewport_bounds();
        let over = match at {
            0 => self.height_over_the_files(),
            _ => Pixels::ZERO,
        };
        let way = rows.bounds_for_item(at);
        let way = way.map(|file| file.top() - page.top() + over);
        let near = way.filter(|way| way.abs() <= page.size.height * FAR);
        let last = rows.item_count().saturating_sub(1);
        let left = rows.max_offset_for_scrollbar().y + rows.scroll_px_offset_for_scrollbar().y;
        let left = rows.bounds_for_item(last).map(|_| left);
        let ends_before = left.zip(near).is_some_and(|(left, way)| way > left);
        self.review.glides.glide = near.filter(|_| !cx.reduce_motion()).map(|way| Glide {
            to: at,
            whole: left.map_or(way, |left| way.min(left)).into(),
            gone: 0.0,
            since: now(cx),
            stands: rows.logical_scroll_top(),
        });
        if near.is_none() || ends_before {
            self.light_the_file(at, cx);
        }
        if self.review.glides.glide.is_none() {
            self.review.shelf.lead_to_the_file(at);
        }
        cx.notify();
    }

    fn light_the_file(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some((session, shown)) = self.review.shelf.shown() else {
            return;
        };
        let Some(path) = shown.path(at) else {
            return;
        };
        let begun = now(cx);
        self.review.glides.found = Some(((*session, path.to_owned()), begun));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FOUND).await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }

    pub(super) fn light_of(&self, session: SessionId, path: &str, cx: &App) -> Option<Hsla> {
        let ((known, found), at) = self.review.glides.found.as_ref()?;
        if *known != session || found != path {
            return None;
        }
        let passed = now(cx).saturating_duration_since(*at);
        let fades = passed.saturating_sub(FOUND).as_secs_f32() / FAST.as_secs_f32();
        let share = match cx.reduce_motion() {
            true if fades > 0.0 => 0.0,
            _ => (1.0 - fades).max(0.0),
        };
        (share > 0.0).then(|| fill::hover(cx).opacity(share))
    }

    pub(super) fn glides_on(&mut self, cx: &App) {
        let now = now(cx);
        self.review
            .glides
            .folds
            .retain(|_, fold| now.saturating_duration_since(fold.since) < fold.rests());
        let Some(mut glide) = self.review.glides.glide.take() else {
            return;
        };
        let rows = self.review.shelf.rows();
        if rows.logical_scroll_top() != glide.stands {
            return;
        }
        let passed = now.saturating_duration_since(glide.since);
        if passed >= OPENS {
            self.review.shelf.lead_to_the_file(glide.to);
            return;
        }
        let gone = glide.whole * opened(passed);
        rows.scroll_by(px(gone - glide.gone));
        glide.gone = gone;
        glide.stands = rows.logical_scroll_top();
        self.review.glides.glide = Some(glide);
    }

    pub(in crate::panel) fn folds_a_file(
        &mut self,
        session: SessionId,
        path: &str,
        is_open: bool,
        cx: &App,
    ) {
        let shelf = &self.review.shelf;
        let page = shelf.rows().viewport_bounds().size.height;
        let at = shelf.shown().and_then(|(_, shown)| {
            (0..shelf.contents().len()).find(|at| shown.path(*at) == Some(path))
        });
        let whole = at.and_then(|at| Some((at, shelf.rows().bounds_for_item(at)?)));
        let whole = whole.map_or(page, |(at, file)| {
            let over = match at {
                0 => self.height_over_the_files(),
                _ => Pixels::ZERO,
            };
            file.size.height - over - size::ROW_XL
        });
        let room = if is_open { page } else { whole.min(page) };
        let place = (session, path.to_owned());
        let now = now(cx);
        let known = self.review.glides.folds.get(&place);
        let since = known.map_or(now, |fold| turned_at(is_open, Some(fold.since), now));
        let room = known.map_or(room, |fold| fold.room);
        let fold = Fold {
            is_open,
            since,
            room,
        };
        self.review.glides.folds.insert(place, fold);
    }

    pub(super) fn folded(
        &self,
        session: SessionId,
        path: &str,
        is_viewed: bool,
        body: impl FnOnce() -> Div,
        cx: &App,
    ) -> Option<Div> {
        let fold = self.review.glides.folds.get(&(session, path.to_owned()));
        let fold = fold.filter(|_| !cx.reduce_motion());
        let Some(fold) = fold else {
            return (!is_viewed).then(body);
        };
        let edge = Edge::at(fold.is_open, Some(fold.since), now(cx));
        let body = body().opacity(edge.words);
        let clip = div().w_full().overflow_hidden();
        Some(clip.max_h(fold.room * edge.opened).child(body))
    }
}
