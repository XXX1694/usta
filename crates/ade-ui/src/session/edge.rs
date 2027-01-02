use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::Location;
use std::time::Instant;

use ade_core::{EventId, TimelineItem};
use gpui_kit::base::TextView;
use gpui_kit::base::text::TextViewState;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Context, Element, ElementId, Entity, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Point, Size, Subscription, Window, fill, point,
    size as area,
};

use super::SessionView;
use super::chapter::opens_a_chapter;
use super::find::Lit;
use super::items::{Shape, body_of, first_word};
use super::paths::linked;
use super::said::dressed;
use super::setting::arriving;
use crate::look::{ActiveLook as _, Material};
use crate::motion::{Edge, now};
use crate::tokens::{sheet, size, space};

const MOST_KEPT: usize = 48;

struct Kept {
    state: Entity<TextViewState>,
    linked: Option<(usize, String)>,
    drawn_at: u64,
    lit: Option<Lit>,
    _watched: Subscription,
}

#[derive(Clone, Copy)]
struct Seen {
    of: EventId,
    row: Size<Pixels>,
    top: Pixels,
    bottom: Pixels,
}

#[derive(Default)]
pub(super) struct Texts {
    kept: HashMap<EventId, Kept>,
    turn: u64,
    top: Cell<Top>,
    seen: Cell<Option<Seen>>,
    rows: RefCell<Vec<(EventId, Pixels)>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Top {
    #[default]
    Unseen,
    Whole,
    Cut {
        line: (EventId, i32),
        since: Option<Instant>,
    },
}

impl Top {
    fn turns(self, line: Option<(EventId, i32)>, now: Instant) -> Self {
        let Some(line) = line else {
            return Top::Whole;
        };
        match self {
            Top::Cut { line: known, .. } if known == line => self,
            Top::Unseen => Top::Cut { line, since: None },
            Top::Whole | Top::Cut { .. } => Top::Cut {
                line,
                since: Some(now),
            },
        }
    }

    fn is_moving(self, now: Instant) -> bool {
        matches!(self, Top::Cut { since: Some(_), .. }) && self.covered(now) < 1.0
    }

    fn covered(self, now: Instant) -> f32 {
        let Top::Cut { since, .. } = self else {
            return 0.0;
        };
        since.map_or(1.0, |since| {
            1.0 - Edge::leaving(now.saturating_duration_since(since)).words
        })
    }
}

impl Texts {
    pub(super) fn begin_anew(&self) {
        self.top.set(Top::Unseen);
    }

    pub(super) fn turn(&mut self) {
        let last = self.turn;
        self.turn += 1;
        let Some(over) = self.kept.len().checked_sub(MOST_KEPT) else {
            return;
        };
        let mut drawn: Vec<u64> = self.kept.values().map(|text| text.drawn_at).collect();
        drawn.sort_unstable();
        let oldest = drawn.get(over).copied().unwrap_or(last).min(last);
        self.kept.retain(|_, text| text.drawn_at >= oldest);
    }
}

fn word_by_word(whole: &str, cx: &mut Context<TextViewState>) -> TextViewState {
    let first = first_word(whole);
    let mut text = TextViewState::markdown(first, cx)
        .hit_testable(true)
        .motion(arriving(false));
    text.push_str(&whole[first.len()..], cx);
    text
}

impl SessionView {
    pub(super) fn keep_text(&mut self, item: &TimelineItem, cx: &mut Context<Self>) {
        let TimelineItem::Text(event) = item else {
            return;
        };
        let (id, whole) = (event.id, body_of(event));
        let turn = self.texts.turn;
        let is_whole = !self.speaks(id);
        if let Some(kept) = self.texts.kept.get_mut(&id) {
            kept.drawn_at = turn;
            let is_known = kept.linked.as_ref().map(|(length, _)| *length) == Some(whole.len());
            if is_whole && !is_known {
                kept.linked = Some((whole.len(), linked(whole).into_owned()));
            }
            let shown = kept.linked.as_ref().filter(|_| is_whole);
            let shown = shown.map_or(whole, |(_, linked)| linked.as_str());
            kept.state.update(cx, |text, cx| text.set_text(shown, cx));
            return;
        }
        let pours = self.pours(id, cx);
        let state = cx.new(|cx| match pours {
            true => word_by_word(whole, cx),
            false => TextViewState::markdown(whole, cx).hit_testable(true),
        });
        let kept = Kept {
            _watched: cx.observe(&state, |_, _, cx| cx.notify()),
            state,
            linked: None,
            drawn_at: turn,
            lit: None,
        };
        self.texts.kept.insert(id, kept);
    }

    pub(super) fn lights_the_found(&mut self, id: EventId, cx: &mut Context<Self>) {
        let Some(kept) = self.texts.kept.get_mut(&id) else {
            return;
        };
        match &self.find {
            Some(find) => find.lights_a_text(id, &kept.state, &mut kept.lit, cx),
            None if kept.lit.take().is_some() => {
                let state = kept.state.clone();
                state.update(cx, |state, cx| state.clear_range_highlights(cx));
            }
            None => {}
        }
    }

    pub(super) fn is_still_read(&self, id: EventId, cx: &App) -> bool {
        let kept = self.texts.kept.get(&id);
        kept.is_some_and(|kept| kept.state.read(cx).is_parsing())
    }

    pub(super) fn kept_text(&self, id: EventId, cx: &App) -> Option<TextView> {
        let kept = self.texts.kept.get(&id)?;
        let text = dressed(TextView::new(&kept.state), self.look_of(id, cx), cx);
        Some(text.motion(arriving(cx.reduce_motion() || !self.speaks(id))))
    }

    fn cut_line(&self, cx: &App) -> Option<(EventId, i32, Pixels)> {
        if !self.follows_the_end() {
            return None;
        }
        let ix = self.list.logical_scroll_top().item_ix;
        let view = self.list.viewport_bounds();
        let row = self.list.bounds_for_item(ix)?;
        let (item, place) = self.item_at(ix, cx)?;
        let lead = Shape::of(&item).gap_after(place.before);
        let into = view.top() - row.top() - lead;
        if into <= sheet::AIR_OVER_LETTERS {
            return None;
        }
        let end = match &item {
            TimelineItem::Text(event) => {
                let across = self.sheet().text_left(view.size.width) + space::S1;
                let rows = self.texts.rows.borrow();
                let then = rows.iter().find(|(known, _)| *known == event.id);
                let moved = then.map_or(Pixels::ZERO, |(_, then)| row.top() - *then);
                let at = point(view.left() + across, view.top() + sheet::INSIDE - moved);
                let hit = self.line_at(event.id, at, cx).map(|line| Seen {
                    of: event.id,
                    row: row.size,
                    top: line.top() + moved - row.top(),
                    bottom: line.bottom() + moved - row.top(),
                });
                let under = view.top() + sheet::INSIDE - row.top();
                let line = hit.or_else(|| self.seen_before(event.id, row.size, under))?;
                self.texts.seen.set(Some(line));
                let above = view.top() - row.top() - line.top;
                (above > sheet::AIR_OVER_LETTERS).then(|| row.top() + line.bottom)?
            }
            TimelineItem::Prompt(event) if opens_a_chapter(body_of(event)) => {
                let line = size::CHAPTER_LINE.px();
                let cut = (into / line).fract();
                (line * cut > sheet::AIR_OVER_LETTERS)
                    .then(|| row.top() + lead + line * (into / line).ceil())?
            }
            _ if row.size.height <= lead + sheet::ONE_OR_TWO_LINES => row.bottom(),
            _ => return None,
        };
        let within = f32::from(end - row.top()).round() as i32;
        (end <= row.bottom()).then_some((item.key(), within, end))
    }

    fn seen_before(&self, of: EventId, row: Size<Pixels>, under: Pixels) -> Option<Seen> {
        let seen = self.texts.seen.get()?;
        let is_there = seen.of == of && seen.row == row;
        (is_there && seen.top < under && under < seen.bottom).then_some(seen)
    }

    fn remember_the_rows(&self, cx: &App) {
        let (first, bottom) = (
            self.list.logical_scroll_top().item_ix,
            self.list.viewport_bounds().bottom(),
        );
        let drawn = (first..self.list.item_count()).map_while(|ix| {
            let row = self.list.bounds_for_item(ix)?;
            let (item, _) = self.item_at(ix, cx)?;
            (row.top() < bottom).then(|| (item.key(), row.top()))
        });
        *self.texts.rows.borrow_mut() = drawn.collect();
    }

    fn line_at(&self, id: EventId, at: Point<Pixels>, cx: &App) -> Option<Bounds<Pixels>> {
        let state = self.texts.kept.get(&id)?.state.read(cx);
        let hit = state.source_offset_for_point(at)?;
        let line = state.bounds_for_source_offset(hit.offset(), hit.affinity())?;
        (line.top() < at.y && line.bottom() > at.y).then_some(line)
    }
}

pub(super) struct CleanStart {
    feed: AnyElement,
    view: Entity<SessionView>,
}

pub(super) fn clean_start(feed: impl IntoElement, cx: &Context<SessionView>) -> CleanStart {
    CleanStart {
        feed: feed.into_any_element(),
        view: cx.entity(),
    }
}

impl CleanStart {
    fn cut_away(&self, bounds: Bounds<Pixels>, cx: &App) -> (Top, Pixels) {
        let view = self.view.read(cx);
        let (cut, at) = (view.cut_line(cx), now(cx));
        let line = cut.map(|(key, within, _)| (key, within));
        let top = view.texts.top.get().turns(line, at);
        let covered = match cx.reduce_motion() {
            true => 1.0,
            false => top.covered(at),
        };
        let high = cut.map_or(Pixels::ZERO, |(_, _, end)| end - bounds.top());
        (top, high.max(Pixels::ZERO) * covered)
    }

    fn covers_what_was_not_known(
        &self,
        bounds: Bounds<Pixels>,
        cut: Pixels,
        window: &mut Window,
        cx: &App,
    ) {
        let view = self.view.read(cx);
        view.remember_the_top(cx);
        view.remember_the_rows(cx);
        let (top, now_cut) = self.cut_away(bounds, cx);
        view.texts.top.set(top);
        if now_cut > cut {
            let ground = cx.look().glass.solid(Material::Pane);
            let cover = Bounds::new(bounds.origin, area(bounds.size.width, now_cut));
            window.paint_quad(fill(cover, ground));
        }
        if top.is_moving(now(cx)) || (now_cut - cut).abs() > sheet::INSIDE {
            window.request_animation_frame();
        }
    }
}

impl Element for CleanStart {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.feed.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.feed.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let (_, cut) = self.cut_away(bounds, cx);
        let origin = point(bounds.left(), bounds.top() + cut);
        let extent = area(bounds.size.width, bounds.size.height - cut);
        let left = ContentMask {
            bounds: Bounds::new(origin, extent),
        };
        window.with_content_mask(Some(left), |window| self.feed.paint(window, cx));
        self.covers_what_was_not_known(bounds, cut, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::motion::WORDS_GO;

    #[test]
    fn a_line_that_leaves_goes_softly_and_one_found_cut_is_covered_at_once() {
        let (key, start) = (EventId::new(), Instant::now());
        let line = Some((key, 24));
        assert_eq!(Top::Unseen.turns(line, start).covered(start), 1.0);
        let goes = Top::Whole.turns(line, start);
        assert_eq!(goes.covered(start), 0.0);
        let later = start + WORDS_GO / 2;
        let goes = goes.turns(line, later);
        assert!((goes.covered(later) - 0.5).abs() < 0.01, "it goes on");
        assert_eq!(goes.covered(start + WORDS_GO), 1.0);
        let next = goes.turns(Some((key, 48)), later);
        assert_eq!(next.covered(later), 0.0, "the next line is still whole");
        assert_eq!(next.turns(None, later), Top::Whole);
    }
}
