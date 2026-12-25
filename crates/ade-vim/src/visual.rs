use std::ops::Range;

use crate::acts::Operator;
use crate::change::Shape;
use crate::commands::Prompt;
use crate::key::Key;
use crate::text::Text;
use crate::vim::{Hand, Mode, Vim};

impl Vim {
    pub(crate) fn chosen(&self, text: Text<'_>, at: usize) -> Range<usize> {
        let (start, last) = (self.anchor.min(at), self.anchor.max(at));
        let last = last.min(text.len());
        match self.mode {
            Mode::VisualLines => text.lines(start.min(last)..last),
            _ => start.min(last)..text.after(last).min(text.len()),
        }
    }

    pub(crate) fn selected(&self, text: Text<'_>, at: usize) -> Option<Range<usize>> {
        self.is_visual().then(|| self.chosen(text, at))
    }

    pub(crate) fn begins_a_choice(&mut self, way: char, hand: &Hand<'_>) {
        self.mode = match way {
            'V' => Mode::VisualLines,
            _ => Mode::Visual,
        };
        self.anchor = hand.at;
    }

    pub(crate) fn operates_on_the_choice(&mut self, operator: Operator, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        let is_lines = self.mode == Mode::VisualLines;
        let ends = (self.anchor.min(hand.at), self.anchor.max(hand.at));
        let shape = Shape::of(text, self.mode, ends);
        let mut place = self.chosen(text, hand.at);
        let is_shifting = matches!(operator, Operator::Indent | Operator::Outdent);
        let takes_a_break = !is_lines && place.end > ends.1 && text.letter(ends.1) == Some('\n');
        if takes_a_break && operator == Operator::Change {
            place.end = ends.1;
        }
        self.recording.is_over(shape);
        hand.at = ends.0;
        self.last_lines = Some(text.lines(ends.0..ends.1));
        self.operates(operator, (place, is_lines || is_shifting), hand);
        if self.is_visual() {
            self.mode = Mode::Normal;
        }
    }

    fn whole_lines(&mut self, operator: Operator, hand: &mut Hand<'_>) {
        self.mode = Mode::VisualLines;
        self.operates_on_the_choice(operator, hand);
    }

    pub(crate) fn obeys_over_a_choice(&mut self, key: Key, hand: &mut Hand<'_>) -> bool {
        match key {
            Key::Esc | Key::Ctrl('[' | 'c') => self.mode = Mode::Normal,
            Key::Letter('v') if self.mode == Mode::Visual => self.mode = Mode::Normal,
            Key::Letter('V') if self.mode == Mode::VisualLines => self.mode = Mode::Normal,
            Key::Letter('v') => self.mode = Mode::Visual,
            Key::Letter('V') => self.mode = Mode::VisualLines,
            Key::Letter('o' | 'O') => std::mem::swap(&mut self.anchor, &mut hand.at),
            Key::Letter(kind @ ('i' | 'a')) => return self.waits_for_an_object(kind == 'a'),
            Key::Letter('r') => return self.waits_for_a_letter_instead(),
            Key::Letter('x') | Key::Delete => self.operates_on_the_choice(Operator::Delete, hand),
            Key::Letter('s') => self.operates_on_the_choice(Operator::Change, hand),
            Key::Letter('u') => self.operates_on_the_choice(Operator::Lower, hand),
            Key::Letter('U') => self.operates_on_the_choice(Operator::Upper, hand),
            Key::Letter('~') => self.operates_on_the_choice(Operator::Swap, hand),
            Key::Letter('X' | 'D') => self.whole_lines(Operator::Delete, hand),
            Key::Letter('C' | 'S' | 'R') => self.whole_lines(Operator::Change, hand),
            Key::Letter('Y') => self.whole_lines(Operator::Yank, hand),
            Key::Letter('J') => self.joins(true, hand),
            Key::Letter('p' | 'P') => self.puts_over_the_choice(hand),
            Key::Letter(':') => {
                let text = hand.sheet.text();
                let ends = self.anchor.min(hand.at)..self.anchor.max(hand.at);
                self.last_lines = Some(text.lines(ends));
                self.mode = Mode::Normal;
                self.prompt = Some(Prompt::over_the_lines());
            }
            key => {
                if let Some(operator) = Operator::of(key) {
                    self.operates_on_the_choice(operator, hand);
                }
            }
        }
        false
    }

    fn puts_over_the_choice(&mut self, hand: &mut Hand<'_>) {
        let clipboard = hand.view.clipboard;
        let Some(kept) = self.registers.gives(self.pending.register, clipboard) else {
            return;
        };
        let is_lines = self.mode == Mode::VisualLines;
        let place = self.chosen(hand.sheet.text(), hand.at);
        let taken = Self::kept_of(&place, is_lines, hand.sheet.text());
        self.recording.changes();
        let words = kept.text.trim_end_matches('\n');
        let new = match (is_lines, kept.is_lines) {
            (true, _) => words.to_owned(),
            (false, true) => format!("\n{words}\n"),
            (false, false) => kept.text.clone(),
        };
        let start = place.start;
        hand.sheet.puts(place, &new);
        let text = hand.sheet.text();
        hand.at = match (is_lines || kept.is_lines, new.contains('\n')) {
            (true, _) => text.first_letter(start + usize::from(!is_lines)),
            (false, true) => start,
            (false, false) => text.before(start + new.len()).map_or(start, |(at, _)| at),
        };
        self.registers.takes(None, taken, false);
        self.mode = Mode::Normal;
    }
}
