use std::collections::VecDeque;

use ade_core::{EventId, SessionId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Permission,
    Question,
    Fall,
    Changes,
    Pr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Matter {
    pub session: SessionId,
    pub kind: Kind,
    pub card: Option<EventId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Heard {
    Waits,
    Decided,
    AnsweredElsewhere,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub decided: usize,
    pub put_off: usize,
}

#[derive(Debug, Default)]
pub(super) struct Run {
    left: VecDeque<Matter>,
    later: Vec<Matter>,
    told_still: Vec<Matter>,
    decided: usize,
    is_answered: bool,
}

impl Run {
    pub(super) fn of(waiting: Vec<Matter>, shown: Option<SessionId>) -> Self {
        let mut left = VecDeque::from(waiting);
        let first = left.front().map(|matter| matter.kind);
        let in_sight = left
            .iter()
            .position(|matter| Some(matter.kind) == first && Some(matter.session) == shown);
        if let Some(matter) = in_sight.and_then(|at| left.remove(at)) {
            left.push_front(matter);
        }
        Self {
            left,
            ..Self::default()
        }
    }

    pub(super) fn here(&self) -> Option<Matter> {
        self.left.front().copied()
    }

    pub(super) fn is_answered(&self) -> bool {
        self.is_answered
    }

    pub(super) fn tally(&self) -> Tally {
        Tally {
            decided: self.decided,
            put_off: self.later.len(),
        }
    }

    pub(super) fn place(&self) -> (usize, usize) {
        let behind = self.decided + self.later.len();
        (behind + 1, behind + self.left.len())
    }

    pub(super) fn decides(&mut self) {
        self.is_answered = !self.left.is_empty();
    }

    pub(super) fn asks_again(&mut self, card: EventId) {
        self.told_still.retain(|matter| matter.card != Some(card));
        if self.here().is_some_and(|here| here.card == Some(card)) {
            self.is_answered = false;
        }
    }

    pub(super) fn goes_on(&mut self) -> Option<Matter> {
        let is_decided = std::mem::take(&mut self.is_answered);
        if let Some(matter) = self.left.pop_front().filter(|_| is_decided) {
            self.decided += 1;
            self.told_still.push(matter);
        }
        self.here()
    }

    pub(super) fn puts_off(&mut self) -> Option<Matter> {
        if self.is_answered {
            return self.goes_on();
        }
        self.later.extend(self.left.pop_front());
        self.here()
    }

    pub(super) fn hears(&mut self, waiting: &[Matter]) -> Heard {
        self.learns_the_cards(waiting);
        let here = self.here();
        self.left
            .retain(|matter| Some(*matter) == here || waiting.contains(matter));
        self.later.retain(|matter| waiting.contains(matter));
        self.told_still.retain(|matter| waiting.contains(matter));
        let new: Vec<Matter> = waiting
            .iter()
            .filter(|matter| !self.knows(matter))
            .copied()
            .collect();
        self.left.extend(new);
        match here.filter(|here| !self.is_answered && !waiting.contains(here)) {
            None => Heard::Waits,
            Some(gone) if gone.card.is_some() => Heard::AnsweredElsewhere,
            Some(_) => Heard::Decided,
        }
    }

    fn knows(&self, matter: &Matter) -> bool {
        let known = self.left.iter().chain(&self.later).chain(&self.told_still);
        known.into_iter().any(|known| known == matter)
    }

    fn learns_the_cards(&mut self, waiting: &[Matter]) {
        for at in 0..self.left.len() {
            let matter = self.left[at];
            let is_unnamed = matter.kind == Kind::Question && matter.card.is_none();
            if !is_unnamed || waiting.contains(&matter) {
                continue;
            }
            let of_the_session = |other: &&Matter| other.session == matter.session;
            let mut cards = waiting.iter().filter(of_the_session);
            if let Some(card) = cards.find(|other| other.card.is_some() && !self.knows(other)) {
                self.left[at] = *card;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(kind: Kind) -> Matter {
        Matter {
            session: SessionId::new(),
            kind,
            card: Some(EventId::new()),
        }
    }

    fn whole(kind: Kind) -> Matter {
        Matter {
            card: None,
            ..card(kind)
        }
    }

    fn three() -> [Matter; 3] {
        [
            card(Kind::Permission),
            card(Kind::Question),
            whole(Kind::Changes),
        ]
    }

    #[test]
    fn an_answer_and_a_put_off_both_go_on_and_are_counted_apart() {
        let all = three();
        let mut run = Run::of(all.to_vec(), None);
        assert_eq!((run.here(), run.place()), (Some(all[0]), (1, 3)));
        run.decides();
        assert_eq!(run.place(), (1, 3), "the answered one still stands there");
        assert_eq!(run.goes_on(), Some(all[1]));
        assert_eq!(run.place(), (2, 3));
        assert_eq!(run.puts_off(), Some(all[2]));
        assert_eq!(run.place(), (3, 3));
        run.decides();
        assert_eq!(run.goes_on(), None);
        let tally = Tally {
            decided: 2,
            put_off: 1,
        };
        assert_eq!(run.tally(), tally);
    }

    #[test]
    fn what_is_new_comes_last_and_moves_nothing() {
        let all = three();
        let mut run = Run::of(all[1..].to_vec(), None);
        assert_eq!(run.hears(&all), Heard::Waits);
        assert_eq!((run.here(), run.place()), (Some(all[1]), (1, 3)));
        run.puts_off();
        assert_eq!(run.puts_off(), Some(all[0]), "a permission too");
        assert_eq!(run.hears(&all), Heard::Waits);
        assert_eq!(run.place(), (3, 3), "what was put off is not new");
    }

    #[test]
    fn what_the_terminal_answered_leaves_the_count() {
        let all = three();
        let mut run = Run::of(all.to_vec(), None);
        assert_eq!(run.hears(&all[..2]), Heard::Waits);
        assert_eq!(run.place(), (1, 2), "one that had not come yet");
        assert_eq!(run.hears(&all[1..2]), Heard::AnsweredElsewhere);
        assert_eq!(run.goes_on(), Some(all[1]));
        assert_eq!((run.place(), run.tally().decided), ((1, 1), 0));
    }

    #[test]
    fn an_answer_that_is_still_told_as_a_question_does_not_come_back() {
        let all = three();
        let mut run = Run::of(all.to_vec(), None);
        run.decides();
        run.goes_on();
        assert_eq!(run.hears(&all), Heard::Waits);
        assert_eq!(run.place(), (2, 3));
        run.hears(&all[1..]);
        run.hears(&all);
        assert_eq!(run.place(), (2, 4), "asked anew it is a new matter");
    }

    #[test]
    fn a_lost_answer_is_asked_for_again() {
        let all = three();
        let lost = all[0].card.unwrap();
        let mut run = Run::of(all.to_vec(), None);
        run.decides();
        run.asks_again(lost);
        assert!(!run.is_answered(), "it stands there still");
        run.decides();
        run.goes_on();
        run.asks_again(lost);
        run.hears(&all);
        assert_eq!(run.place(), (2, 4), "it comes back at the end");
    }

    #[test]
    fn what_is_no_card_is_decided_when_it_is_gone_and_a_question_learns_its_card() {
        let asks = whole(Kind::Question);
        let changes = whole(Kind::Changes);
        let named = Matter {
            card: Some(EventId::new()),
            ..asks
        };
        let mut run = Run::of(vec![asks, changes], None);
        assert_eq!(run.hears(&[named, changes]), Heard::Waits);
        assert_eq!((run.here(), run.place()), (Some(named), (1, 2)));
        run.puts_off();
        assert_eq!(run.hears(&[named]), Heard::Decided);
    }

    #[test]
    fn what_is_in_sight_comes_first_among_its_kind_only() {
        let all = [
            card(Kind::Permission),
            card(Kind::Permission),
            card(Kind::Question),
        ];
        let begins = |shown: Matter| Run::of(all.to_vec(), Some(shown.session)).here();
        assert_eq!(begins(all[1]), Some(all[1]));
        assert_eq!(begins(all[2]), Some(all[0]));
    }
}
