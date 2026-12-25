use std::mem;

use crate::acts::Operator;
use crate::ask::{Ask, Scroll};
use crate::commands::Prompt;
use crate::key::Key;
use crate::motion::{Asked, Column, Motion, Move, Sought, covered, is_as_good_as_lines};
use crate::text::Class;
use crate::vim::{Hand, Mode, Vim};
use crate::words::{over_words, to_the_end_of_the_word};

const MOST: usize = 99_999;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Waits {
    #[default]
    Nothing,
    AfterG,
    AfterZ,
    AfterBigZ,
    Letter {
        is_back: bool,
        stops_before: bool,
    },
    Instead,
    Object {
        is_whole: bool,
    },
    Register,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Pending {
    count: Option<usize>,
    pub(crate) of_the_motion: Option<usize>,
    pub(crate) operator: Option<Operator>,
    pub(crate) register: Option<char>,
    waits: Waits,
    shown: String,
}

impl Pending {
    pub(crate) fn counted(count: Option<usize>) -> Self {
        Self {
            count,
            ..Self::default()
        }
    }

    pub(crate) fn times(&self) -> Option<usize> {
        match (self.count, self.of_the_motion) {
            (None, None) => None,
            (first, second) => {
                let times = first.unwrap_or(1).saturating_mul(second.unwrap_or(1));
                Some(times.min(MOST))
            }
        }
    }

    pub(crate) fn wants_a_letter(&self) -> bool {
        matches!(self.waits, Waits::Letter { .. } | Waits::Instead)
    }

    pub(crate) fn shown(&self) -> String {
        self.shown.clone()
    }

    fn counts(&mut self, key: Key) -> bool {
        let count = match self.operator.is_some() {
            true => &mut self.of_the_motion,
            false => &mut self.count,
        };
        let Some(digit) = key.digit().filter(|digit| *digit > 0 || count.is_some()) else {
            return false;
        };
        let more = count.unwrap_or(0).saturating_mul(10).saturating_add(digit);
        *count = Some(more.min(MOST));
        true
    }
}

fn shown_as(key: Key) -> Option<String> {
    match key {
        Key::Letter(letter) => Some(letter.to_string()),
        Key::Ctrl(letter) => Some(format!("^{}", letter.to_ascii_uppercase())),
        _ => None,
    }
}

impl Vim {
    pub(crate) fn is_visual(&self) -> bool {
        matches!(self.mode, Mode::Visual | Mode::VisualLines)
    }

    pub(crate) fn obeys(&mut self, key: Key, hand: &mut Hand<'_>) {
        self.pending.shown.extend(shown_as(key));
        let goes_on = match mem::take(&mut self.pending.waits) {
            Waits::Nothing => self.begins(key, hand),
            Waits::Register => {
                if let Key::Letter(name) = key {
                    self.pending.register = Some(name);
                }
                matches!(key, Key::Letter(_))
            }
            Waits::Letter {
                is_back,
                stops_before,
            } => {
                if let Key::Letter(letter) = key {
                    let sought = Sought {
                        letter,
                        is_back,
                        stops_before,
                    };
                    self.sought = Some(sought);
                    self.moves(Motion::Find(sought), hand);
                }
                false
            }
            Waits::Instead => {
                match key {
                    Key::Letter(letter) => self.puts_a_letter(letter, hand),
                    Key::Enter => self.puts_a_letter('\n', hand),
                    _ => {}
                }
                false
            }
            Waits::Object { is_whole } => {
                if let Key::Letter(letter) = key {
                    self.takes_an_object(letter, is_whole, hand);
                }
                false
            }
            Waits::AfterG => self.after_g(key, hand),
            Waits::AfterZ => {
                let scroll = match key {
                    Key::Letter('z' | '.') => Some(Scroll::Middle),
                    Key::Letter('t') | Key::Enter => Some(Scroll::Top),
                    Key::Letter('b' | '-') => Some(Scroll::Bottom),
                    _ => None,
                };
                hand.asks.extend(scroll.map(Ask::Scroll));
                false
            }
            Waits::AfterBigZ => {
                hand.asks.extend(match key {
                    Key::Letter('Z') => Some(Ask::SaveAndClose),
                    Key::Letter('Q') => Some(Ask::CloseAnyway),
                    _ => None,
                });
                false
            }
        };
        if !goes_on {
            self.ends_the_command();
        }
    }

    fn waits_for(&mut self, waits: Waits) -> bool {
        self.pending.waits = waits;
        true
    }

    fn begins(&mut self, key: Key, hand: &mut Hand<'_>) -> bool {
        if self.pending.counts(key) {
            self.recording.takes_back_the_digit();
            return true;
        }
        let letter = |is_back, stops_before| Waits::Letter {
            is_back,
            stops_before,
        };
        match key {
            Key::Letter('"') => return self.waits_for(Waits::Register),
            Key::Letter('g') => return self.waits_for(Waits::AfterG),
            Key::Letter('f') => return self.waits_for(letter(false, false)),
            Key::Letter('F') => return self.waits_for(letter(true, false)),
            Key::Letter('t') => return self.waits_for(letter(false, true)),
            Key::Letter('T') => return self.waits_for(letter(true, true)),
            Key::Letter(sign @ ('/' | '?')) => {
                self.prompt = Some(Prompt::of(sign));
                return true;
            }
            Key::Letter(way @ (';' | ',')) => {
                self.seeks_again(way == ',', hand);
                return false;
            }
            Key::Letter(way @ ('n' | 'N' | '*' | '#')) => {
                self.goes_to_a_found_place(way, hand);
                return false;
            }
            Key::Ctrl('d' | 'u' | 'f' | 'b') => {
                self.leafs(key, hand);
                return false;
            }
            _ => {}
        }
        if let Some(motion) = Motion::of(key) {
            self.moves(motion, hand);
            return false;
        }
        if self.is_visual() {
            return self.obeys_over_a_choice(key, hand);
        }
        if let Some(operator) = Operator::of(key) {
            return self.takes_an_operator(operator, hand);
        }
        if let Some(operator) = self.pending.operator {
            if operator.is_doubled_by(key) {
                self.takes_the_same_operator(operator, hand);
                return false;
            }
            return match key {
                Key::Letter(kind @ ('i' | 'a')) => self.waits_for(Waits::Object {
                    is_whole: kind == 'a',
                }),
                _ => false,
            };
        }
        match key {
            Key::Letter('z') => return self.waits_for(Waits::AfterZ),
            Key::Letter('Z') => return self.waits_for(Waits::AfterBigZ),
            Key::Letter('r') => return self.waits_for(Waits::Instead),
            Key::Letter(':') => {
                self.prompt = Some(Prompt::of(':'));
                return false;
            }
            Key::Letter(way @ ('v' | 'V')) => self.begins_a_choice(way, hand),
            Key::Ctrl('o') => hand.asks.push(Ask::GoBack),
            Key::Ctrl('i') => hand.asks.push(Ask::GoAhead),
            _ => self.does(key, hand),
        }
        false
    }

    pub(crate) fn waits_for_an_object(&mut self, is_whole: bool) -> bool {
        self.waits_for(Waits::Object { is_whole })
    }

    pub(crate) fn waits_for_a_letter_instead(&mut self) -> bool {
        self.waits_for(Waits::Instead)
    }

    fn after_g(&mut self, key: Key, hand: &mut Hand<'_>) -> bool {
        let motion = match key {
            Key::Letter('g') => Motion::ToTheTop,
            Key::Letter('e') => Motion::WordEndBack { is_big: false },
            Key::Letter('E') => Motion::WordEndBack { is_big: true },
            Key::Letter('j') => Motion::Down,
            Key::Letter('k') => Motion::Up,
            Key::Letter('_') => Motion::LastLetter,
            Key::Letter('d') => {
                hand.asks.push(Ask::Definition);
                return false;
            }
            Key::Letter('J') => {
                self.joins(false, hand);
                return false;
            }
            key => {
                let Some(operator) = Operator::after_g(key) else {
                    return false;
                };
                if self.is_visual() {
                    self.operates_on_the_choice(operator, hand);
                    return false;
                }
                return self.takes_an_operator(operator, hand);
            }
        };
        self.moves(motion, hand);
        false
    }

    fn takes_an_operator(&mut self, operator: Operator, hand: &mut Hand<'_>) -> bool {
        match self.pending.operator {
            None => {
                self.pending.operator = Some(operator);
                true
            }
            Some(known) if known == operator => {
                self.takes_the_same_operator(operator, hand);
                false
            }
            Some(_) => false,
        }
    }

    pub(crate) fn takes_the_same_operator(&mut self, operator: Operator, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        let mut last = text.line_start(hand.at);
        for _ in 1..self.pending.times().unwrap_or(1) {
            let next = text.next_line(last);
            last = next.filter(|it| *it <= text.last_line()).unwrap_or(last);
        }
        let place = text.line_start(hand.at)..text.line_end(last);
        self.operates(operator, (place, true), hand);
    }

    pub(crate) fn moves(&mut self, motion: Motion, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        let column = self.column.unwrap_or(Column::At(text.column(hand.at)));
        let asked = Asked {
            at: hand.at,
            count: self.pending.times(),
            column,
            is_for_an_operator: self.pending.operator.is_some(),
            is_over_a_choice: self.is_visual(),
        };
        let moved = match (self.pending.operator, motion) {
            (Some(Operator::Change), Motion::Word { is_big })
                if text.class(hand.at, is_big) != Class::Blank =>
            {
                to_the_end_of_the_word(text, &asked, is_big)
            }
            (Some(_), Motion::Word { is_big }) => over_words(text, &asked, is_big),
            _ => motion.moves(text, &asked),
        };
        self.column = match motion {
            _ if self.pending.operator.is_some() => None,
            _ if motion.keeps_the_column() => Some(column),
            Motion::LineEnd => Some(Column::Last),
            _ => None,
        };
        if let Some(moved) = moved {
            self.goes(moved, hand);
        }
    }

    pub(crate) fn goes(&mut self, moved: Move, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        match self.pending.operator {
            None if self.is_visual() => hand.at = moved.to,
            None => hand.at = text.stays(moved.to),
            Some(operator) => {
                let (from, (place, is_lines)) = (hand.at, covered(text, hand.at, moved));
                let is_lines =
                    is_lines || operator == Operator::Delete && is_as_good_as_lines(text, &place);
                self.operates(operator, (place, is_lines), hand);
                if operator == Operator::Yank {
                    hand.at = from.min(moved.to);
                }
            }
        }
    }
}
