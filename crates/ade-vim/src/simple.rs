use crate::acts::Operator;
use crate::ask::Ask;
use crate::insert::Inserting;
use crate::key::Key;
use crate::motion::Motion;
use crate::vim::{Hand, Vim};

impl Vim {
    pub(crate) fn does(&mut self, key: Key, hand: &mut Hand<'_>) {
        let times = self.pending.times();
        match key {
            Key::Letter('x') | Key::Delete => {
                self.with_a_motion(Operator::Delete, Motion::Right, hand);
            }
            Key::Letter('X') => self.with_a_motion(Operator::Delete, Motion::Left, hand),
            Key::Letter('D') => self.with_a_motion(Operator::Delete, Motion::LineEnd, hand),
            Key::Letter('C') => self.changes_to(Motion::LineEnd, hand),
            Key::Letter('s') => self.changes_to(Motion::Right, hand),
            Key::Letter('S') => self.over_whole_lines(Operator::Change, hand),
            Key::Letter('Y') => self.over_whole_lines(Operator::Yank, hand),
            Key::Letter('p') => self.puts_what_was_kept(false, hand),
            Key::Letter('P') => self.puts_what_was_kept(true, hand),
            Key::Letter('J') => self.joins(true, hand),
            Key::Letter('~') => self.swaps_the_case(hand),
            Key::Letter('u') => hand.asks.push(Ask::Undo(times.unwrap_or(1))),
            Key::Ctrl('r') => hand.asks.push(Ask::Redo(times.unwrap_or(1))),
            Key::Letter('.') if !self.recording.is_playing() => self.repeats(times, hand),
            Key::Letter(way @ ('i' | 'I' | 'a' | 'A' | 'o' | 'O')) => {
                self.goes_into_the_text(way, times.unwrap_or(1), hand);
            }
            _ => {}
        }
    }

    fn with_a_motion(&mut self, operator: Operator, motion: Motion, hand: &mut Hand<'_>) {
        self.pending.operator = Some(operator);
        self.moves(motion, hand);
    }

    fn changes_to(&mut self, motion: Motion, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        if text.is_an_empty_line(hand.at) {
            return self.goes_into_the_text('i', 1, hand);
        }
        self.with_a_motion(Operator::Change, motion, hand);
    }

    fn over_whole_lines(&mut self, operator: Operator, hand: &mut Hand<'_>) {
        self.pending.operator = Some(operator);
        self.takes_the_same_operator(operator, hand);
    }

    fn swaps_the_case(&mut self, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        let end = text.line_end(hand.at);
        let mut to = hand.at;
        for _ in 0..self.pending.times().unwrap_or(1) {
            to = text.after(to).min(end);
        }
        if to > hand.at {
            let place = hand.at..to;
            self.operates(Operator::Swap, (place, false), hand);
            hand.at = to;
        }
    }

    fn goes_into_the_text(&mut self, way: char, times: usize, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        let (start, end) = (text.line_start(hand.at), text.line_end(hand.at));
        let indent = text.indent(hand.at).to_owned();
        let inserting = match way {
            'I' => Inserting::at(start + indent.len(), times),
            'a' => Inserting::at(text.after(hand.at).min(end), times),
            'A' => Inserting::at(end, times),
            'o' => {
                hand.sheet.puts(end..end, &format!("\n{indent}"));
                Inserting::at(end + 1 + indent.len(), times).on_a_new_line(&indent)
            }
            'O' => {
                hand.sheet.puts(start..start, &format!("{indent}\n"));
                Inserting::at(start + indent.len(), times).on_a_new_line(&indent)
            }
            _ => Inserting::at(hand.at, times),
        };
        self.enters_the_text(inserting, hand);
    }
}
