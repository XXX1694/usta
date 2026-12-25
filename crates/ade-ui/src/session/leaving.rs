use std::time::{Duration, Instant};

use ade_core::asked::revealed;
use ade_core::{EventId, TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, Role, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::arrivals::{Closed, closing};
use super::cards::{answered_command, decided, icon_of};
use super::entry;
use super::items::{Place, Shape};
use crate::ids;
use crate::motion::{Edge, now};
use crate::surface::Card as _;
use crate::tokens::{Type, motion, sheet, space};
use crate::widgets::mono;

#[derive(Clone, Copy, Debug)]
pub(super) struct Leaving {
    card: EventId,
    after: EventId,
    before: Shape,
    closed: Closed,
    stays: bool,
}

pub(super) fn answer_shown(passed: Duration) -> f32 {
    let since = passed.saturating_sub(motion::ENDING_BARE);
    (since.as_secs_f32() / motion::ENDING_COMES.as_secs_f32()).min(1.0)
}

fn first_line(command: &str) -> String {
    let line = command.trim().lines().next().unwrap_or_default();
    revealed(line).into_owned()
}

impl Leaving {
    fn stands_until(&self) -> Instant {
        let stands = match self.stays {
            true => motion::ANSWER_STANDS,
            false => Duration::ZERO,
        };
        self.closed.since + stands
    }

    fn is_over(&self, now: Instant) -> bool {
        now >= self.stands_until() + motion::LEAVES
    }
}

impl SessionView {
    pub(super) fn leaves_after(&mut self, card: EventId, row: usize, cx: &mut Context<Self>) {
        let at = now(cx);
        self.leaving.retain(|leaving| !leaving.is_over(at));
        let Some(closed) = self.arrivals.closed(card) else {
            return;
        };
        let is_fresh = at.saturating_duration_since(closed.since) < motion::LEAVES;
        let before = row.checked_sub(1).and_then(|row| self.item_at(row, cx));
        let Some((before, _)) = before.filter(|_| is_fresh) else {
            return;
        };
        let is_a_command = self
            .event_of(card, cx)
            .is_some_and(|event| answered_command(event).is_some());
        let another_asks = self
            .shown
            .is_some_and(|session| self.cockpit.read(cx).has_open_card(session));
        let leaving = Leaving {
            card,
            after: before.key(),
            before: Shape::of(&before),
            closed,
            stays: is_a_command && !another_asks,
        };
        if leaving.stays {
            self.wake_to_leave(leaving.stands_until() - at, cx);
        }
        self.leaving.push(leaving);
    }

    fn wake_to_leave(&mut self, stands: Duration, cx: &mut Context<Self>) {
        let over = cx.background_executor().timer(stands);
        self.leaves = cx.spawn(async move |this, cx| {
            over.await;
            let _ = this.update(cx, |view, cx| {
                view.hold_where_it_stands();
                view.settles(cx);
                cx.notify();
            });
        });
    }

    fn event_of<'a>(&self, card: EventId, cx: &'a App) -> Option<&'a TraceEvent> {
        let state = self.cockpit.read(cx).state();
        state.timeline(self.shown?)?.event(card).map(AsRef::as_ref)
    }

    fn decision_on(&self, card: EventId, cx: &App) -> Option<(IconName, &'static str)> {
        match &self.event_of(card, cx)?.payload {
            TracePayload::Permission { tool, decision, .. } => {
                decision.map(|decision| (icon_of(decision), decided(decision, tool)))
            }
            _ => None,
        }
    }

    pub(super) fn left_after(
        &self,
        item: EventId,
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let own = self.leaving.iter().filter(|leaving| leaving.after == item);
        own.filter_map(|leaving| match leaving.stays {
            true => self.answered_row(leaving, window, cx),
            false => self.folding_card(leaving, window, cx),
        })
        .collect()
    }

    fn answered_row(
        &self,
        leaving: &Leaving,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let (at, until) = (now(cx), leaving.stands_until());
        let event = self.event_of(leaving.card, cx)?;
        let command = first_line(answered_command(event)?);
        let (icon, word) = self.decision_on(leaving.card, cx)?;
        let said = h_flex()
            .gap(space::S2)
            .child(
                mono(command, cx)
                    .line_height(sheet::ENTRY)
                    .min_w_0()
                    .truncate(),
            )
            .child(div().flex_none().child(word));
        let row = entry::answered(
            ids::answered_command(leaving.card),
            leaving.card,
            icon,
            word,
            said,
            self.sheet(),
            cx,
        );
        let place = Place {
            before: Some(leaving.before),
        };
        if at < until {
            let closed = leaving.closed;
            let edge = Edge::shown(false, Some(closed.since), window, cx);
            let passed = at.saturating_duration_since(closed.since);
            let edge = Edge {
                words: if cx.reduce_motion() {
                    1.0
                } else {
                    answer_shown(passed)
                },
                ..edge
            };
            let tall = closed.tall - self.covered_since(closed.foot, cx);
            let look = self.fading_look(leaving.card, leaving.closed.since, cx);
            return Some(closing(edge, tall, place, self.sheet(), row, look, cx));
        }
        let edge = Edge::shown(false, Some(until), window, cx);
        let gap = Shape::Row.gap_after(place.before);
        (edge != Edge::NOTHING).then(|| {
            div()
                .w_full()
                .h((gap + sheet::ENTRY) * edge.opened)
                .overflow_hidden()
                .opacity(edge.words)
                .child(div().pt(gap).child(row))
                .into_any_element()
        })
    }

    pub(super) fn fading_look(
        &self,
        card: EventId,
        since: Instant,
        cx: &App,
    ) -> Option<AnyElement> {
        let gone = now(cx).saturating_duration_since(since);
        let words = Edge::leaving(gone).words;
        if words <= 0.0 || cx.reduce_motion() {
            return None;
        }
        let look = self.last_look(card, cx)?;
        let look = div()
            .absolute()
            .top(space::S4)
            .left(sheet::SLIP)
            .right(sheet::SLIP_END)
            .opacity(words)
            .child(look);
        Some(look.into_any_element())
    }

    fn folding_card(
        &self,
        leaving: &Leaving,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let Closed { since, tall, foot } = leaving.closed;
        let left = Edge::shown(false, Some(since), window, cx).opened;
        if left <= 0.0 {
            return None;
        }
        let passed = now(cx).saturating_duration_since(since);
        let whole = (tall - self.covered_since(foot, cx)).max(Pixels::ZERO) * left;
        let height = (whole - space::S6).max(Pixels::ZERO);
        let word = self
            .decision_on(leaving.card, cx)
            .map_or("", |(_, word)| word);
        let word = SharedString::from(word);
        let told = div()
            .id(ids::decided_now(leaving.card))
            .role(Role::Status)
            .aria_label(word.clone())
            .absolute()
            .top(space::S4)
            .left(sheet::SLIP)
            .type_title()
            .text_color(cx.theme().foreground)
            .opacity(answer_shown(passed))
            .child(word)
            .test_support();
        let card = div()
            .relative()
            .ml(-sheet::SLIP)
            .mr(-sheet::SLIP_END)
            .h(height)
            .overflow_hidden()
            .slip(cx)
            .opacity((left * 2.0).min(1.0))
            .children(self.fading_look(leaving.card, leaving.closed.since, cx))
            .child(told);
        let room = div()
            .w_full()
            .h(whole)
            .overflow_hidden()
            .pt(space::S6)
            .child(self.sheet().row(None, card));
        Some(room.into_any_element())
    }
}
