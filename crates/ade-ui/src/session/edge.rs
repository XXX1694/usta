use std::cell::Cell;
use std::collections::HashMap;
use std::time::Instant;

use ade_core::{EventId, TimelineItem};
use gpui_kit::base::TextView;
use gpui_kit::base::text::TextViewState;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Entity, Pixels, Subscription, Window, canvas, fill, point, px,
    size as area,
};

use super::SessionView;
use super::items::{body_of, first_word};
use super::prompt::opens_a_chapter;
use super::said::dressed;
use super::sheet::Sheet;
use crate::motion::now;
use crate::tokens::{motion, sheet, size, space};

const INSIDE: Pixels = px(1.);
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
    top: Cell<Option<(usize, Pixels, Instant)>>,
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

    fn rests(&self, window: &Window, cx: &App) -> bool {
        if self.list.is_following_tail() {
            return true;
        }
        let top = self.list.logical_scroll_top();
        let at = now(cx);
        let since = match self.texts.top.get() {
            Some((item, into, since)) if (item, into) == (top.item_ix, top.offset_in_item) => since,
            _ => at,
        };
        self.texts
            .top
            .set(Some((top.item_ix, top.offset_in_item, since)));
        let rests = at.saturating_duration_since(since) >= motion::REST;
        if !rests {
            window.request_animation_frame();
        }
        rests
    }

    fn end_of_the_cut_line(&self, window: &Window, cx: &App) -> Option<Pixels> {
        if !self.rests(window, cx) {
            return None;
        }
        let top = self.list.logical_scroll_top();
        let view = self.list.viewport_bounds();
        let row = self.list.bounds_for_item(top.item_ix)?;
        let (item, place) = self.item_at(top.item_ix, cx)?;
        let into = view.top() - row.top();
        if into <= INSIDE {
            return None;
        }
        let end = match &item {
            TimelineItem::Text(event) => {
                let across = self.sheet().text_left(view.size.width) + space::S1;
                let at = point(view.left() + across, view.top() + INSIDE);
                self.end_of_the_line_at(event.id, at, cx)?
            }
            TimelineItem::Prompt(event) => {
                let lead = match place.before {
                    Some(_) => sheet::CHAPTER,
                    None => space::S6,
                };
                let line = size::CHAPTER_LINE;
                match into {
                    into if into < lead => row.top() + lead,
                    _ if !opens_a_chapter(body_of(event)) => return None,
                    into => row.top() + lead + line * ((into - lead) / line).ceil(),
                }
            }
            _ if row.size.height <= ONE_OR_TWO_LINES => row.bottom(),
            _ => return None,
        };
        (end > view.top() + INSIDE && end <= row.bottom()).then_some(end)
    }

    fn end_of_the_line_at(
        &self,
        id: EventId,
        at: gpui_kit::Point<Pixels>,
        cx: &App,
    ) -> Option<Pixels> {
        let state = self.texts.kept.get(&id)?.state.read(cx);
        let hit = state.source_offset_for_point(at)?;
        let line = state.bounds_for_source_offset(hit.offset(), hit.affinity())?;
        (line.top() < at.y && line.bottom() > at.y).then(|| line.bottom())
    }
}

pub(super) fn clean_start(sheet: Sheet, cx: &Context<SessionView>) -> impl IntoElement + use<> {
    let entity = cx.entity();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let Some(end) = entity.read(cx).end_of_the_cut_line(window, cx) else {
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
