use std::collections::HashMap;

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
use super::items::{Shape, body_of, first_word};
use super::paths::linked;
use super::said::dressed;
use super::setting::arriving;
use super::sheet::Sheet;
use crate::tokens::{sheet, size, space};

const MOST_KEPT: usize = 48;

struct Kept {
    state: Entity<TextViewState>,
    linked: Option<(usize, String)>,
    drawn_at: u64,
    _watched: Subscription,
}

#[derive(Default)]
pub(super) struct Texts {
    kept: HashMap<EventId, Kept>,
    turn: u64,
}

impl Texts {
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
        };
        self.texts.kept.insert(id, kept);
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

    fn end_of_the_cut_line(&self, cx: &App) -> Option<Pixels> {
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
        (end <= row.bottom()).then_some(end)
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
            entity.read(cx).remember_the_top(cx);
            let Some(end) = entity.read(cx).end_of_the_cut_line(cx) else {
                return;
            };
            let text = sheet.text_left(bounds.size.width);
            let from = (text - sheet::GAP - sheet::MARGIN).max(px(0.));
            let reach = text - from + sheet::MEASURE + sheet::EDGE;
            let origin = point(bounds.left() + from, bounds.top());
            let extent = area(
                reach.min(bounds.size.width - from - space::S3),
                end - bounds.top(),
            );
            window.paint_quad(fill(Bounds::new(origin, extent), cx.theme().background));
        },
    )
    .absolute()
    .inset_0()
}
