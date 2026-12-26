use crate::acts::Operator;
use crate::ask::{Ask, Scroll};
use crate::key::Key;
use crate::motion::{Motion, Move, Reach, Sought};
use crate::object::Object;
use crate::vim::{Hand, Mode, Vim};

impl Vim {
    pub(crate) fn seeks_again(&mut self, is_across: bool, hand: &mut Hand<'_>) {
        let Some(sought) = self.sought else {
            return;
        };
        let sought = Sought {
            is_back: sought.is_back != is_across,
            ..sought
        };
        let text = hand.sheet.text();
        let beside = match sought.is_back {
            true => text.before(hand.at).map(|(at, _)| at),
            false => Some(text.after(hand.at)),
        };
        let stands_beside = beside.is_some_and(|at| text.letter(at) == Some(sought.letter));
        let is_once = self.pending.times().unwrap_or(1) == 1;
        if sought.stops_before && stands_beside && is_once {
            self.pending.of_the_motion = Some(2);
        }
        self.moves(Motion::Find(sought), hand);
    }

    pub(crate) fn takes_an_object(&mut self, letter: char, is_whole: bool, hand: &mut Hand<'_>) {
        let times = self.pending.times().unwrap_or(1);
        let text = hand.sheet.text();
        let object = Object::of(letter);
        let goes_on =
            object.is_some_and(Object::goes_on) && self.is_visual() && self.anchor < hand.at;
        let from = match goes_on {
            true => text.after(hand.at).min(text.end()),
            false => hand.at,
        };
        let around = |times: usize| object?.around(text, from, times, is_whole);
        let chosen = self.selected(text, hand.at);
        let found = around(times);
        let is_known = found
            .as_ref()
            .is_some_and(|found| Some(&found.place) == chosen.as_ref());
        let found = match is_known && self.is_visual() && self.anchor != hand.at {
            true => around(times + 1),
            false => found,
        };
        let Some(found) = found else {
            return;
        };
        match self.pending.operator {
            Some(operator) => {
                let start = found.place.start;
                self.operates(operator, (found.place, found.is_lines), hand);
                if operator == Operator::Yank {
                    hand.at = start;
                }
            }
            None if self.is_visual() && !found.place.is_empty() => {
                if !goes_on {
                    self.anchor = found.place.start;
                }
                hand.at = text.before(found.place.end).map_or(0, |(at, _)| at);
                if found.is_lines {
                    self.mode = Mode::VisualLines;
                }
            }
            None => {}
        }
    }

    pub(crate) fn leafs(&mut self, key: Key, hand: &mut Hand<'_>) {
        let (is_back, halves) = match key {
            Key::Ctrl('u') => (true, 1),
            Key::Ctrl('b') => (true, 2),
            Key::Ctrl('f') => (false, 2),
            _ => (false, 1),
        };
        let lines = self.pending.times().unwrap_or(1) * halves * hand.view.half_a_page.max(1);
        let text = hand.sheet.text();
        let now = text.number_of(hand.at);
        let to = match is_back {
            true => now.saturating_sub(lines).max(1),
            false => now + lines,
        };
        let to = text.first_letter(text.line_numbered(to));
        self.goes(
            Move {
                to,
                reach: Reach::Lines,
            },
            hand,
        );
        hand.asks.push(Ask::Scroll(Scroll::Middle));
    }
}
