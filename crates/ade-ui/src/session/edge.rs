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
use super::items::{Shape, body_of, first_word};
use super::prompt::opens_a_chapter;
use super::said::dressed;
use super::sheet::Sheet;
use crate::tokens::{sheet, size, space};

const INSIDE: Pixels = px(1.);
const AIR_OVER_LETTERS: Pixels = px(6.);
const ONE_OR_TWO_LINES: Pixels = px(64.);

struct Kept {
    state: Entity<TextViewState>,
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
        self.kept.retain(|_, text| text.drawn_at >= last);
        self.turn += 1;
    }
}

impl SessionView {
    pub(super) fn keep_text(&mut self, item: &TimelineItem, cx: &mut Context<Self>) {
        let TimelineItem::Text(event) = item else {
            return;
        };
        let (id, whole) = (event.id, body_of(event));
        let written = match self.pours(id) {
            true => first_word(whole),
            false => whole,
        };
        let turn = self.texts.turn;
        let kept = self.texts.kept.entry(id).or_insert_with(|| {
            let state = cx.new(|cx| TextViewState::markdown(written, cx).hit_testable(true));
            Kept {
                _watched: cx.observe(&state, |_, _, cx| cx.notify()),
                state,
                drawn_at: turn,
            }
        });
        kept.drawn_at = turn;
        kept.state.update(cx, |text, cx| text.set_text(written, cx));
    }

    pub(super) fn kept_text(&self, id: EventId, cx: &App) -> Option<TextView> {
        let kept = self.texts.kept.get(&id)?;
        Some(dressed(TextView::new(&kept.state), cx))
    }

    fn end_of_the_cut_line(&self, cx: &App) -> Option<Pixels> {
        if !self.list.is_following_tail() {
            return None;
        }
        let ix = self.list.logical_scroll_top().item_ix;
        let view = self.list.viewport_bounds();
        let row = self.list.bounds_for_item(ix)?;
        let (item, place) = self.item_at(ix, cx)?;
        let lead = Shape::of(&item).gap_after(place.before);
        let into = view.top() - row.top() - lead;
        if into <= AIR_OVER_LETTERS {
            return None;
        }
        let end = match &item {
            TimelineItem::Text(event) => {
                let across = self.sheet().text_left(view.size.width) + space::S1;
                let at = point(view.left() + across, view.top() + INSIDE);
                let line = self.line_at(event.id, at, cx)?;
                (view.top() - line.top() > AIR_OVER_LETTERS).then(|| line.bottom())?
            }
            TimelineItem::Prompt(event) if opens_a_chapter(body_of(event)) => {
                let line = size::CHAPTER_LINE;
                let cut = (into / line).fract();
                (line * cut > AIR_OVER_LETTERS)
                    .then(|| row.top() + lead + line * (into / line).ceil())?
            }
            _ if row.size.height <= lead + ONE_OR_TWO_LINES => row.bottom(),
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
