use regex::Regex;

use crate::ask::{Ask, News};
use crate::motion::{Move, Reach};
use crate::pattern::{of_a_word, pattern};
use crate::text::{Class, Text};
use crate::vim::{Hand, Vim};

fn next(text: Text<'_>, sought: &Regex, at: usize, is_back: bool) -> Option<usize> {
    if is_back {
        let mut last = None;
        for found in sought.find_iter(text.0) {
            if found.start() >= at && last.is_some() {
                break;
            }
            if found.start() < at {
                last = Some(found.start());
            }
        }
        return last.or_else(|| sought.find_iter(text.0).last().map(|found| found.start()));
    }
    let from = text.after(at);
    let ahead = sought.find_at(text.0, from.min(text.len()));
    let around = || sought.find(text.0);
    ahead.or_else(around).map(|found| found.start())
}

impl Vim {
    pub(crate) fn seeks(&mut self, written: &str, is_back: bool, hand: &mut Hand<'_>) {
        if !written.is_empty() {
            let Some(made) = pattern(written) else {
                let told = News::NotAPattern(written.to_owned());
                return hand.asks.push(Ask::Tell(told));
            };
            self.pattern = Some((made, is_back));
        }
        self.goes_on_seeking(is_back, hand);
    }

    pub(crate) fn goes_to_a_found_place(&mut self, way: char, hand: &mut Hand<'_>) {
        let is_back = match way {
            '*' | '#' => {
                let Some(word) = word_under(hand.sheet.text(), hand.at) else {
                    return;
                };
                let (start, word) = word;
                let written = of_a_word(word);
                self.pattern = pattern(&written).map(|made| (made, way == '#'));
                hand.at = match self.pending.operator {
                    None => start,
                    Some(_) => hand.at,
                };
                way == '#'
            }
            way => {
                let Some((_, is_back)) = self.pattern else {
                    return;
                };
                is_back != (way == 'N')
            }
        };
        self.goes_on_seeking(is_back, hand);
    }

    fn goes_on_seeking(&mut self, is_back: bool, hand: &mut Hand<'_>) {
        let Some((sought, _)) = self.pattern.clone() else {
            return;
        };
        let text = hand.sheet.text();
        let mut at = hand.at;
        for _ in 0..self.pending.times().unwrap_or(1) {
            let Some(found) = next(text, &sought, at, is_back) else {
                let told = News::NotFound(sought.as_str().to_owned());
                return hand.asks.push(Ask::Tell(told));
            };
            at = found;
        }
        self.column = None;
        let moved = Move {
            to: at,
            reach: Reach::Before,
        };
        self.goes(moved, hand);
    }
}

fn word_under(text: Text<'_>, at: usize) -> Option<(usize, &str)> {
    let end = text.line_end(at);
    let mut from = at;
    while from < end && text.class(from, false) != Class::Word {
        from = text.after(from);
    }
    if from >= end {
        return None;
    }
    let mut start = from;
    while let Some((before, _)) = text.before(start) {
        if text.class(before, false) != Class::Word {
            break;
        }
        start = before;
    }
    let mut last = from;
    while last < end && text.class(last, false) == Class::Word {
        last = text.after(last);
    }
    Some((start, &text.0[start..last]))
}
