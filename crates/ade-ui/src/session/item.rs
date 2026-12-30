use ade_core::{AgentStatus, EventId, TimelineItem};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Window, div};

use super::crew::Part;
use super::items::{Place, Shape};
use super::reader::Reading;
use super::{SessionView, cards, items};
use crate::ids;
use crate::motion::Reveal;

impl SessionView {
    pub(super) fn item_at(&self, ix: usize, cx: &App) -> Option<(TimelineItem, Place)> {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.state().session(self.shown?)?;
        let items = cockpit.state().timeline(session.id)?.items();
        let item = items.get(ix)?.clone();
        let before = ix.checked_sub(1).and_then(|before| items.get(before));
        let leads_before = ix.checked_sub(1).and_then(|at| self.crew_lead(at, cx));
        let place = Place {
            before: match leads_before {
                Some(_) => Some(Shape::Block),
                None => before.map(Shape::of),
            },
        };
        Some((item, place))
    }

    pub(super) fn shown_status(&self, cx: &App) -> AgentStatus {
        self.shown
            .and_then(|id| self.cockpit.read(cx).state().session(id))
            .map_or(AgentStatus::Idle, |session| session.agent_status)
    }

    pub(super) fn reveal(&self, key: EventId, window: &Window, cx: &App) -> Reveal {
        Reveal::new(
            &ids::timeline_detail(key),
            self.is_expanded(key),
            self.folds.since(key),
            window,
            cx,
        )
    }

    pub(super) fn render_item(
        &mut self,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some((item, place)) = self.item_at(ix, cx) else {
            return div().into_any_element();
        };
        let key = item.key();
        self.hold(&item, window, cx);
        self.wake_until_ready(key, window, cx);
        self.count_along(&item, cx);
        self.hears_an_offer(&item, cx);
        if let TimelineItem::Prompt(event) = &item {
            self.keep_paste(event);
            self.look_at_enclosed(event, cx);
        }
        if let Some(Part::Leads(crew)) = self.crew_at(ix, cx) {
            for member in crew.iter().map(|member| member.key()) {
                if self.is_expanded(member) {
                    self.readings
                        .entry(member)
                        .or_insert_with(|| Reading::new(cx));
                    self.page_room = cards::room(true, window);
                }
            }
        }
        let is_twice = self.is_told_below(&item, cx) || self.is_told_by_its_call(ix, &item, cx);
        let follows = matches!(self.crew_at(ix, cx), Some(Part::Follows));
        let is_quiet = self.is_a_quiet_offer(&item, cx);
        let is_below = self.stands_below(key);
        if self.is_silent(&item, cx) || is_twice || follows || is_quiet || is_below {
            let left = self.left_after(key, window, cx);
            let nothing = v_flex().w_full().children(left).into_any_element();
            return self.held(ix, &item, nothing, cx).into_any_element();
        }
        self.keep_text(&item, cx);
        self.lights_the_found(key, cx);
        if self.is_still_read(key, cx) {
            self.steady.waits_for(ix);
        }
        self.keep_figure(&item, cx);
        let body = items::item(self, ix, &item, place, window, cx);
        let body = self.placed(&item, place, body, window, cx);
        let left = self.left_after(key, window, cx);
        let body = match left.is_empty() {
            true => body,
            false => v_flex()
                .w_full()
                .child(body)
                .children(left)
                .into_any_element(),
        };
        self.held(ix, &item, body, cx).into_any_element()
    }
}
