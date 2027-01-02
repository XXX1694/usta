use ade_core::{EventId, SessionId, TaskSession, TaskState, Timeline};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, KeyDownEvent, ListOffset, Pixels, Role, SharedString,
    TestSupportExt, Window, div,
};

use super::SessionView;
use crate::closed::Part;
use crate::ids;
use crate::tokens::{size, workline as token};
use crate::workline::{Goes, WorkLine};

impl SessionView {
    pub fn line(&self) -> &Entity<WorkLine> {
        &self.line
    }

    fn stands_alone(&self, cx: &App) -> bool {
        let cockpit = self.cockpit.read(cx);
        let is_beside = cockpit.beside_shown().is_some() || cockpit.shows_the_chat_aside();
        Part::Line.is_open() && !self.is_behind() && !is_beside
    }

    pub(super) fn may_have_a_line(&self, session: &TaskSession, cx: &App) -> bool {
        session.talks_in_the_chat() && self.stands_alone(cx)
    }

    pub(super) fn has_a_line(&self, session: SessionId, cx: &App) -> bool {
        self.stands_alone(cx) && self.cockpit.read(cx).line_of(session).is_some()
    }

    pub(crate) fn place_of_the_line(&self, cx: &App) -> Option<(Pixels, Pixels)> {
        let shown = self.shown.filter(|shown| self.has_a_line(*shown, cx))?;
        let is_shown = self.cockpit.read(cx).selected() == Some(shown);
        let (room, sheet) = (self.room.get(), self.sheet());
        is_shown.then(|| (sheet.text_left(room), sheet.measure(room)))
    }

    pub(crate) fn requests_in_sight(&self, cx: &App) -> Option<(usize, usize)> {
        let cockpit = self.cockpit.read(cx);
        let shown = self.shown?;
        let (line, timeline) = (cockpit.line_of(shown)?, cockpit.state().timeline(shown)?);
        let top = self.list.logical_scroll_top().item_ix;
        let ends = self.list.viewport_bounds().bottom();
        let is_in_sight = |row: &usize| {
            let bounds = self.list.bounds_for_item(*row);
            bounds.is_some_and(|bounds| bounds.top() < ends)
        };
        let bottom = (top..self.list.item_count())
            .take_while(is_in_sight)
            .last()?;
        let requests = line.requests().iter().enumerate();
        let rows = requests.filter_map(|(at, it)| Some((at, timeline.row_of(it.id)?)));
        let rows: Vec<(usize, usize)> = rows.collect();
        let over = |edge: usize| {
            let above = rows.iter().rev().find(|(_, row)| *row <= edge);
            above.map(|(at, _)| *at)
        };
        let last = over(bottom)?;
        Some((over(top).unwrap_or(last), last))
    }

    pub(crate) fn shows_the_card(&self, cx: &App) -> bool {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|shown| state.timeline(shown));
        let card = timeline.and_then(Timeline::awaiting_user);
        card.is_none_or(|card| self.cards.is_seen(card.key()) != Some(false))
    }

    pub(super) fn goes_along_the_line(&mut self, goes: Goes, cx: &mut Context<Self>) {
        match goes {
            Goes::ToTheEnd => {
                self.jump_to_latest(cx);
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.shows_the_edits_of_now(cx));
            }
            Goes::To {
                request,
                at,
                is_led,
            } => {
                self.cockpit.update(cx, |cockpit, cx| {
                    cockpit.shows_the_edits_of((request, at), cx);
                });
                if !self.stands_at(request, cx) {
                    return self.arrive_at(request, at, cx);
                }
                if !is_led {
                    self.light(request, cx);
                }
            }
        }
    }

    fn stands_at(&mut self, request: EventId, cx: &mut Context<Self>) -> bool {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|shown| state.timeline(shown));
        let Some(item_ix) = timeline.and_then(|told| told.row_of(request)) else {
            return false;
        };
        self.goes_elsewhere();
        self.list.scroll_to(ListOffset {
            item_ix,
            offset_in_item: Pixels::ZERO,
        });
        cx.notify();
        true
    }

    pub fn goes_by_requests(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(shown) = self.shown.filter(|shown| self.has_a_line(*shown, cx)) else {
            return;
        };
        let cockpit = self.cockpit.read(cx);
        let (line, timeline) = (cockpit.line_of(shown), cockpit.state().timeline(shown));
        let Some((line, timeline)) = line.zip(timeline) else {
            return;
        };
        let top = self.list.logical_scroll_top();
        let is_begun = top.offset_in_item > Pixels::ZERO;
        let requests = line.requests();
        let row = |at: &usize| timeline.row_of(requests[*at].id);
        let mut all = 0..requests.len();
        let to = match forward {
            true => all.find(|at| row(at).is_some_and(|row| row > top.item_ix)),
            false => all.rfind(|at| {
                row(at).is_none_or(|row| row < top.item_ix || row == top.item_ix && is_begun)
            }),
        };
        let goes = match (to, forward) {
            (Some(at), _) => Goes::To {
                request: requests[at].id,
                at: requests[at].at,
                is_led: true,
            },
            (None, true) => Goes::ToTheEnd,
            (None, false) => return,
        };
        self.goes_along_the_line(goes, cx);
    }

    pub(super) fn step_beside(&self, session: &TaskSession, cx: &App) -> Option<SharedString> {
        let has_room = self.sheet().annotated() && self.has_a_line(session.id, cx);
        let mut tasks = session.tasks.iter().filter(|_| has_room);
        let step = tasks.find(|task| task.state == TaskState::InProgress)?;
        Some(step.title.clone().into())
    }

    pub(super) fn keys_of_the_line(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let (left, wide) = self.place_of_the_line(cx)?;
        let line = self.line.read(cx);
        let (said, at, all) = line.spoken(cx)?;
        let keys = div()
            .id(ids::LINE_KEYS)
            .absolute()
            .top(size::island_head() - token::BAND / 2.)
            .left(left)
            .w(wide)
            .h(token::BAND)
            .role(Role::Slider)
            .aria_label(say::line::line_of_work())
            .aria_value(said)
            .aria_numeric_value(at as f64)
            .aria_min_numeric_value(1.)
            .aria_max_numeric_value(all as f64)
            .on_key_down(cx.listener(Self::key_on_the_line))
            .test_support()
            .track_focus(line.focus());
        Some(keys.into_any_element())
    }

    fn key_on_the_line(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let key = event.keystroke.key.as_str();
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.selected_session();
        let looks_back = session.is_some_and(|it| cockpit.edits_of_a_request(it).is_some());
        if key == "escape" && looks_back {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.shows_the_edits_of_now(cx));
        } else if key == "escape" {
            self.focus_composer(window, cx);
        } else if !self.line.update(cx, |line, cx| line.takes_a_key(key, cx)) {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }
}
