use ade_core::{EventId, QuestionAnswer, SessionId, TimelineItem, TracePayload, UserReply};
use gpui_kit::{ClickEvent, Context, FocusHandle, KeyDownEvent, Window, px};

use super::super::SessionView;
use super::super::island::Part;
use super::Held;
use super::tall::Head;

impl Held {
    pub(super) fn is_seen(&self) -> bool {
        self.measured.get().card > px(0.)
    }

    pub(crate) fn takes_keys(&self) -> bool {
        self.notes.is_some() || (!self.whole && (self.is_cut() || !self.is_seen()))
    }

    pub(super) fn is_read(&self, window: &Window) -> bool {
        self.takes_keys() || self.reading.focus.is_focused(window)
    }

    pub(crate) fn first_stop(&self) -> &FocusHandle {
        if self.is_final {
            &self.deny
        } else if self.takes_keys() {
            &self.reading.focus
        } else {
            &self.allow
        }
    }
}

fn numbered(key: &str) -> Option<usize> {
    key.parse::<usize>().ok()?.checked_sub(1)
}

fn stepped(key: &str, from: Option<usize>, count: usize) -> Option<usize> {
    match (key, from) {
        ("up" | "left", Some(from)) => Some((from + count - 1) % count),
        ("down" | "right", Some(from)) => Some((from + 1) % count),
        ("up" | "down" | "left" | "right", None) => Some(0),
        _ => None,
    }
}

impl SessionView {
    pub(crate) fn reach_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let waiting: Vec<(usize, TimelineItem)> = self
            .cockpit
            .read(cx)
            .shown_session()
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .map(|timeline| timeline.items().iter().enumerate())
            .into_iter()
            .flatten()
            .filter(|(_, item)| item.awaits_user() && !self.replied.contains(&item.key()))
            .map(|(row, item)| (row, item.clone()))
            .collect();
        let here = waiting.iter().position(|(_, item)| {
            self.cards
                .card(item.key())
                .is_some_and(|card| card.contains_focused(window, cx))
        });
        let next = here.map_or(waiting.len().saturating_sub(1), |here| {
            (here + 1) % waiting.len()
        });
        if let Some((row, item)) = waiting.get(next) {
            self.reach(*row, item, window, cx);
        }
    }

    pub(in super::super) fn reach(
        &mut self,
        row: usize,
        item: &TimelineItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hold(item, window, cx);
        if let Some(first) = self.first_stop(item.key()) {
            let is_in_the_feed = !self.stands_below(item.key());
            if is_in_the_feed && row + 1 < self.list.item_count() {
                self.goes_elsewhere();
            }
            if is_in_the_feed {
                self.list.scroll_to_reveal_item(row);
                if let Some(held) = self.cards.get(item.key()) {
                    held.head.set(Head::Sought);
                }
            }
            window.focus(&first, cx);
            cx.notify();
        }
    }

    fn first_stop(&self, card: EventId) -> Option<FocusHandle> {
        if let Some(held) = self.cards.get(card) {
            return Some(held.first_stop().clone());
        }
        let options = self.cards.options(card)?;
        let chosen = self.choice(card).unwrap_or_default();
        Some(options.options.get(chosen).unwrap_or(&options.card).clone())
    }

    pub(in super::super) fn give_back(
        &mut self,
        card: EventId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let held = self
            .cards
            .card(card)
            .is_some_and(|card| card.contains_focused(window, cx));
        if held {
            self.composer
                .update(cx, |composer, cx| composer.focus(window, cx));
        }
    }

    pub(in super::super) fn drop_answered(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let timeline = self.cockpit.read(cx).state().timeline(session);
        let waits = |card: EventId| {
            timeline
                .and_then(|timeline| timeline.event(card))
                .is_some_and(|event| event.awaits_user())
        };
        let answered: Vec<EventId> = self
            .cards
            .of(session)
            .filter(|card| !waits(*card))
            .collect();
        for card in answered {
            self.give_back(card, window, cx);
            if self.stood_on(card) {
                self.hold_where_it_stands();
                self.goes_to_the_end();
            }
            self.last_seen = self.cards.let_go(card);
            self.close_slip(card, cx);
        }
    }

    pub(super) fn question_key(
        &mut self,
        card: EventId,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.takes_a_letter_back(card, event, window, cx) {
            return cx.stop_propagation();
        }
        let Some(options) = self.cards.options(card) else {
            return;
        };
        let count = options.options.len();
        let on = options
            .options
            .iter()
            .position(|option| option.is_focused(window));
        let key = event.keystroke.key.as_str();
        let many = options.picked.is_some();
        if event.keystroke.modifiers.modified() || self.replied.contains(&card) || count == 0 {
            return;
        }
        if key == "enter" && !many && on.is_some() && on == self.choice(card) {
            cx.stop_propagation();
            if !event.is_held {
                self.answer(card, None, window, cx);
            }
            return;
        }
        let walks = on.is_some() || options.card.is_focused(window);
        if let Some(option) = numbered(key).filter(|option| *option < count) {
            cx.stop_propagation();
            if event.is_held {
                return;
            }
            self.bring_into_sight(Part::Answer(option));
            if many {
                return self.pick(card, option, None, cx);
            }
            if self.is_meant(card, None, cx) {
                self.choose(card, option, cx);
                self.answer(card, None, window, cx);
            }
            return;
        }
        let next = stepped(key, on, count).filter(|_| walks);
        let Some(next) = next else {
            return;
        };
        let target = options.options[next].clone();
        cx.stop_propagation();
        self.choose(card, next, cx);
        window.focus(&target, cx);
    }

    pub(super) fn point_at(
        &mut self,
        card: EventId,
        option: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.choose(card, option, cx);
        let target = self
            .cards
            .options(card)
            .filter(|options| options.card.contains_focused(window, cx))
            .and_then(|options| options.options.get(option).cloned());
        if let Some(target) = target {
            window.focus(&target, cx);
        }
    }

    pub(super) fn answer(
        &mut self,
        card: EventId,
        click: Option<&ClickEvent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.choice(card) else {
            return;
        };
        let asked = self
            .shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .and_then(|timeline| timeline.event(card));
        let Some((session_id, request_id)) = asked.and_then(|event| match &event.payload {
            TracePayload::Question { request_id, .. } => {
                Some((event.session_id, request_id.clone()))
            }
            _ => None,
        }) else {
            return;
        };
        let reply = UserReply::Question {
            session_id,
            request_id,
            answer: QuestionAnswer::Chosen { index },
        };
        self.reply_if_meant(card, click, reply, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{numbered, stepped};

    #[test]
    fn a_number_names_an_option_and_arrows_go_round() {
        assert_eq!(numbered("1"), Some(0));
        assert_eq!(numbered("0"), None);
        assert_eq!(numbered("a"), None);
        assert_eq!(stepped("down", Some(2), 3), Some(0));
        assert_eq!(stepped("up", Some(0), 3), Some(2));
        assert_eq!(stepped("down", None, 3), Some(0));
        assert_eq!(stepped("tab", Some(0), 3), None);
    }
}
