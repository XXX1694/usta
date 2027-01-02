use std::time::{Duration, Instant};

use ade_core::asked::revealed;
use ade_core::{EventId, TimelineItem, TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Pixels, Role, SharedString, Task, TestSupportExt, Window, div,
};

use super::SessionView;
use super::arrivals::{Closed, closing};
use super::cards::{allowed_command, told_of};
use super::entry;
use super::items::{Place, Shape};
use crate::ids;
use crate::motion::{Edge, now};
use crate::surface::Card as _;
use crate::tokens::{Type, motion, sheet, space};
use crate::widgets::mono;

const MORE: &str = "…";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    Folds,
    Stands,
    Remains,
}

pub(super) struct Leaving {
    card: EventId,
    after: EventId,
    before: Shape,
    closed: Closed,
    fate: Fate,
    _wakes: Task<()>,
}

pub(super) fn answer_shown(passed: Duration) -> f32 {
    let since = passed.saturating_sub(motion::ENDING_BARE);
    (since.as_secs_f32() / motion::ENDING_COMES.as_secs_f32()).min(1.0)
}

fn first_line(command: &str, whole: &str) -> String {
    let line = command.trim().lines().next().unwrap_or_default();
    let line = revealed(line).into_owned();
    match whole.trim().lines().nth(1) {
        Some(_) => format!("{line} {MORE}"),
        None => line,
    }
}

fn whole_command<'a>(event: &'a TraceEvent, command: &'a str) -> &'a str {
    match &event.payload {
        TracePayload::Permission {
            asked: Some(asked), ..
        } => asked.shown(),
        _ => command,
    }
}

pub(super) fn told_aloud(card: EventId, words: String, row: AnyElement) -> AnyElement {
    div()
        .id(ids::decided_now(card))
        .w_full()
        .role(Role::Status)
        .aria_label(words)
        .child(row)
        .test_support()
        .into_any_element()
}

impl Leaving {
    fn stands_until(&self) -> Option<Instant> {
        match self.fate {
            Fate::Folds => Some(self.closed.since),
            Fate::Stands => Some(self.closed.since + motion::ANSWER_STANDS),
            Fate::Remains => None,
        }
    }

    fn is_over(&self, now: Instant) -> bool {
        let until = self.stands_until();
        until.is_some_and(|until| now >= until + motion::LEAVES)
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
            .is_some_and(|event| allowed_command(event).is_some());
        let another_asks = self
            .shown
            .is_some_and(|session| self.cockpit.read(cx).has_open_card(session));
        let (fate, _wakes) = match is_a_command && !another_asks {
            true => (Fate::Stands, self.decide_its_fate(card, cx)),
            false => (Fate::Folds, Task::ready(())),
        };
        self.leaving.push(Leaving {
            card,
            after: before.key(),
            before: Shape::of(&before),
            closed,
            fate,
            _wakes,
        });
    }

    fn decide_its_fate(&self, card: EventId, cx: &Context<Self>) -> Task<()> {
        let over = cx.background_executor().timer(motion::ANSWER_STANDS);
        cx.spawn(async move |this, cx| {
            over.await;
            let _ = this.update(cx, |view, cx| view.leaves_or_remains(card, cx));
        })
    }

    fn leaves_or_remains(&mut self, card: EventId, cx: &mut Context<Self>) {
        let after = self.leaving.iter().find(|leaving| leaving.card == card);
        let Some(after) = after.map(|leaving| leaving.after) else {
            return;
        };
        let last = self.told_items(cx).last().map(TimelineItem::key);
        if last != Some(after) {
            let own = self.leaving.iter_mut().find(|own| own.card == card);
            own.into_iter().for_each(|own| own.fate = Fate::Remains);
            return;
        }
        self.hold_where_it_stands();
        self.settles(cx);
        cx.notify();
    }

    pub(super) fn makes_room_for_a_card(&mut self, card: EventId, cx: &App) {
        let told = self.told_items(cx).iter().map(TimelineItem::key);
        let told: Vec<EventId> = told.take_while(|key| *key != card).collect();
        let last = told.last().copied();
        for leaving in &mut self.leaving {
            let has_words_under_it = last.is_some_and(|last| last != leaving.after);
            if leaving.fate == Fate::Stands && has_words_under_it {
                leaving.fate = Fate::Remains;
            }
        }
        self.leaving.retain(|leaving| leaving.fate != Fate::Stands);
    }

    fn event_of<'a>(&self, card: EventId, cx: &'a App) -> Option<&'a TraceEvent> {
        let state = self.cockpit.read(cx).state();
        state.timeline(self.shown?)?.event(card).map(AsRef::as_ref)
    }

    pub(super) fn decision_on(&self, card: EventId, cx: &App) -> Option<(IconName, SharedString)> {
        match &self.event_of(card, cx)?.payload {
            TracePayload::Permission {
                tool,
                decision,
                asked,
                settled,
                ..
            } => decision.map(|decision| told_of(decision, *settled, tool, asked.as_ref())),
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
        own.filter_map(|leaving| match leaving.fate {
            Fate::Folds => self.folding_card(leaving, window, cx),
            Fate::Stands | Fate::Remains => self.allowed_row(leaving, window, cx),
        })
        .collect()
    }

    fn allowed_row(
        &self,
        leaving: &Leaving,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let (at, until) = (now(cx), leaving.stands_until());
        let event = self.event_of(leaving.card, cx)?;
        let command = allowed_command(event)?;
        let command = first_line(command, whole_command(event, command));
        let (icon, word) = self.decision_on(leaving.card, cx)?;
        let spoken = command.clone();
        let said = h_flex()
            .gap(space::S2)
            .child(
                mono(command, cx)
                    .line_height(sheet::ENTRY)
                    .min_w_0()
                    .truncate(),
            )
            .child(div().flex_none().child(word.clone()));
        let row = entry::answered(
            ids::allowed_command(leaving.card),
            leaving.card,
            icon,
            word.clone(),
            said,
            self.sheet(),
            cx,
        );
        let row = told_aloud(leaving.card, format!("{word}. {spoken}"), row);
        let place = Place {
            before: Some(leaving.before),
        };
        let gap = Shape::Row.gap_after(place.before);
        let row = div().w_full().pt(gap).child(row).into_any_element();
        let Some(until) = until.filter(|until| at >= *until) else {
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
        };
        let edge = Edge::shown(false, Some(until), window, cx);
        (edge != Edge::NOTHING).then(|| {
            div()
                .w_full()
                .h((gap + sheet::ENTRY) * edge.opened)
                .overflow_hidden()
                .opacity(edge.words)
                .child(row)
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
            .map(|(_, word)| word)
            .unwrap_or_default();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_of_several_lines_says_that_it_goes_on() {
        assert_eq!(first_line("npm test", "npm test\n"), "npm test");
        let whole = "npm install\nnpm run typecheck";
        assert_eq!(first_line("npm install", whole), "npm install …");
    }
}
