use std::cell::Cell;
use std::collections::HashMap;
use std::time::Instant;

use ade_core::{EventId, TimelineItem};
use gpui_kit::base::TextView;
use gpui_kit::base::text::TextViewState;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Entity, Pixels, Point, Subscription, canvas, fill, point, px,
    size as area,
};

use super::SessionView;
use super::chapter::opens_a_chapter;
use super::find::Lit;
use super::items::{Shape, body_of, first_word};
use super::paths::linked;
use super::said::dressed;
use super::setting::arriving;
use super::sheet::Sheet;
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

#[derive(Default)]
pub(super) struct Texts {
    kept: HashMap<EventId, Kept>,
    turn: u64,
    top: Cell<Top>,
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
                let at = point(view.left() + across, view.top() + sheet::INSIDE);
                let line = self.line_at(event.id, at, cx)?;
                (view.top() - line.top() > sheet::AIR_OVER_LETTERS).then(|| line.bottom())?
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

    fn line_at(&self, id: EventId, at: Point<Pixels>, cx: &App) -> Option<Bounds<Pixels>> {
        let state = self.texts.kept.get(&id)?.state.read(cx);
        let hit = state.source_offset_for_point(at)?;
        let line = state.bounds_for_source_offset(hit.offset(), hit.affinity())?;
        (line.top() < at.y && line.bottom() > at.y).then_some(line)
    }
}

pub(super) fn clean_start(sheet: Sheet, cx: &Context<SessionView>) -> impl IntoElement + use<> {
    let entity = cx.entity();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let view = entity.read(cx);
            view.remember_the_top(cx);
            let cut = view.cut_line(cx);
            let line = cut.map(|(key, within, _)| (key, within));
            let (seen, at) = (&view.texts.top, now(cx));
            seen.set(seen.get().turns(line, at));
            let Some((_, _, end)) = cut else {
                return;
            };
            let covered = match cx.reduce_motion() {
                true => 1.0,
                false => seen.get().covered(at),
            };
            if covered < 1.0 {
                window.request_animation_frame();
            }
            let text = sheet.text_left(bounds.size.width);
            let from = (text - sheet::GAP - sheet::MARGIN).max(px(0.));
            let reach = text - from + sheet::MEASURE + sheet::EDGE;
            let origin = point(bounds.left() + from, bounds.top());
            let extent = area(
                reach.min(bounds.size.width - from - space::S3),
                end - bounds.top(),
            );
            let ground = cx.theme().background.opacity(covered);
            window.paint_quad(fill(Bounds::new(origin, extent), ground));
        },
    )
    .absolute()
    .inset_0()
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
