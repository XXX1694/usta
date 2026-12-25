use std::ops::Range;

use crate::ask::Ask;
use crate::insert::Inserting;
use crate::key::Key;
use crate::registers::{Kept, is_of_the_system};
use crate::text::Text;
use crate::vim::{Hand, Mode, Vim};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operator {
    Delete,
    Change,
    Yank,
    Indent,
    Outdent,
    Lower,
    Upper,
    Swap,
}

impl Operator {
    pub(crate) fn of(key: Key) -> Option<Self> {
        Some(match key {
            Key::Letter('d') => Operator::Delete,
            Key::Letter('c') => Operator::Change,
            Key::Letter('y') => Operator::Yank,
            Key::Letter('>') => Operator::Indent,
            Key::Letter('<') => Operator::Outdent,
            _ => return None,
        })
    }

    pub(crate) fn after_g(key: Key) -> Option<Self> {
        Some(match key {
            Key::Letter('u') => Operator::Lower,
            Key::Letter('U') => Operator::Upper,
            Key::Letter('~') => Operator::Swap,
            _ => return None,
        })
    }
}

impl Operator {
    pub(crate) fn is_doubled_by(self, key: Key) -> bool {
        match self {
            Operator::Lower => key == Key::Letter('u'),
            Operator::Upper => key == Key::Letter('U'),
            Operator::Swap => key == Key::Letter('~'),
            _ => Self::of(key) == Some(self),
        }
    }
}

fn swapped(letter: char) -> String {
    match letter.is_uppercase() {
        true => letter.to_lowercase().collect(),
        false => letter.to_uppercase().collect(),
    }
}

fn outdented<'a>(line: &'a str, unit: &str) -> &'a str {
    if let Some(rest) = line.strip_prefix('\t') {
        return rest;
    }
    let most = unit.len().max(1);
    let blank = line
        .bytes()
        .take(most)
        .take_while(|byte| *byte == b' ')
        .count();
    &line[blank..]
}

impl Vim {
    fn keeps(&mut self, kept: Kept, is_yanked: bool, hand: &mut Hand<'_>) {
        let name = self.pending.register;
        if name.is_some_and(is_of_the_system) {
            hand.asks.push(Ask::Copy(kept.text.clone()));
        }
        self.registers.takes(name, kept, is_yanked);
    }

    pub(crate) fn kept_of(place: &Range<usize>, is_lines: bool, text: Text<'_>) -> Kept {
        let mut kept = text.0[place.clone()].to_owned();
        if is_lines {
            kept.push('\n');
        }
        Kept {
            text: kept,
            is_lines,
        }
    }

    pub(crate) fn operates(
        &mut self,
        operator: Operator,
        (place, is_lines): (Range<usize>, bool),
        hand: &mut Hand<'_>,
    ) {
        if place.is_empty() && !is_lines && operator != Operator::Change {
            return;
        }
        if operator != Operator::Yank {
            self.recording.changes();
        }
        match operator {
            Operator::Delete => self.deletes(place, is_lines, hand),
            Operator::Change => self.changes(place, is_lines, hand),
            Operator::Yank => {
                let text = hand.sheet.text();
                let kept = Self::kept_of(&place, is_lines, text);
                self.keeps(kept, true, hand);
            }
            Operator::Indent | Operator::Outdent => {
                let times = match self.is_visual() {
                    true => self.pending.times().unwrap_or(1),
                    false => 1,
                };
                shifts(place, (operator == Operator::Indent, times), hand);
            }
            Operator::Lower | Operator::Upper | Operator::Swap => {
                let text = &hand.sheet.text().0[place.clone()];
                let new: String = match operator {
                    Operator::Lower => text.to_lowercase(),
                    Operator::Upper => text.to_uppercase(),
                    _ => text.chars().map(swapped).collect(),
                };
                hand.at = place.start;
                hand.sheet.puts(place, &new);
            }
        }
    }

    fn deletes(&mut self, place: Range<usize>, is_lines: bool, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        let kept = Self::kept_of(&place, is_lines, text);
        self.keeps(kept, false, hand);
        if !is_lines {
            hand.at = place.start;
            hand.sheet.puts(place, "");
            return;
        }
        let gone = match place.end < hand.sheet.text().len() {
            true => place.start..place.end + 1,
            false => place.start.saturating_sub(1)..place.end,
        };
        hand.sheet.puts(gone, "");
        let text = hand.sheet.text();
        let line = place.start.min(text.last_line());
        hand.at = text.first_letter(line);
    }

    fn changes(&mut self, place: Range<usize>, is_lines: bool, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        let kept = Self::kept_of(&place, is_lines, text);
        let indent = match is_lines {
            true => text.indent(place.start).to_owned(),
            false => String::new(),
        };
        if !kept.text.is_empty() {
            self.keeps(kept, false, hand);
        }
        let from = place.start + indent.len();
        hand.sheet.puts(place, &indent);
        self.mode = Mode::Normal;
        self.enters_the_text(Inserting::at(from, 1).after_a_blank(indent.len()), hand);
    }

    pub(crate) fn puts_a_letter(&mut self, letter: char, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        if self.is_visual() {
            let place = self.chosen(text, hand.at);
            let new = text.0[place.clone()].chars().map(|known| match known {
                '\n' => known,
                _ => letter,
            });
            let new: String = new.collect();
            self.recording.changes();
            hand.at = place.start;
            hand.sheet.puts(place, &new);
            self.mode = Mode::Normal;
            return;
        }
        let times = self.pending.times().unwrap_or(1);
        let mut end = hand.at;
        for _ in 0..times {
            if end >= text.line_end(hand.at) {
                return;
            }
            end = text.after(end);
        }
        self.recording.changes();
        let new = match letter {
            '\n' => "\n".to_owned(),
            letter => letter.to_string().repeat(times),
        };
        let from = hand.at;
        hand.sheet.puts(from..end, &new);
        hand.at = match letter {
            '\n' => from + 1,
            letter => from + new.len() - letter.len_utf8(),
        };
    }

    pub(crate) fn joins(&mut self, with_a_space: bool, hand: &mut Hand<'_>) {
        let text = hand.sheet.text();
        let (start, times) = match self.is_visual() {
            true => {
                let place = self.chosen(text, hand.at);
                let lines = text.0[place.clone()].trim_end_matches('\n');
                (place.start, lines.matches('\n').count().max(1))
            }
            false => (hand.at, self.pending.times().unwrap_or(2).max(2) - 1),
        };
        for _ in 0..times {
            let text = hand.sheet.text();
            let end = text.line_end(start);
            let Some(next) = text
                .next_line(start)
                .filter(|next| *next <= text.last_line())
            else {
                break;
            };
            self.recording.changes();
            let begins = next + text.indent(next).len();
            let is_closed = text.letter(begins) == Some(')');
            let is_empty = begins >= text.line_end(next);
            let ends_blank = text.0[text.line_start(start)..end].ends_with([' ', '\t']);
            let is_first_empty = text.line_start(start) == end;
            let needs_none = is_closed || is_empty || ends_blank || is_first_empty;
            match with_a_space {
                true => hand
                    .sheet
                    .puts(end..begins, if needs_none { "" } else { " " }),
                false => hand.sheet.puts(end..next, ""),
            }
            hand.at = end;
        }
        self.mode = Mode::Normal;
    }

    pub(crate) fn puts_what_was_kept(&mut self, is_before: bool, hand: &mut Hand<'_>) {
        let clipboard = hand.view.clipboard;
        let Some(kept) = self.registers.gives(self.pending.register, clipboard) else {
            return;
        };
        self.recording.changes();
        let times = self.pending.times().unwrap_or(1);
        let text = hand.sheet.text();
        if !kept.is_lines {
            let at = match is_before || text.is_an_empty_line(hand.at) {
                true => hand.at,
                false => text.after(hand.at).min(text.line_end(hand.at)),
            };
            let new = kept.text.repeat(times);
            hand.sheet.puts(at..at, &new);
            hand.at = match new.contains('\n') {
                true => at,
                false => hand
                    .sheet
                    .text()
                    .before(at + new.len())
                    .map_or(at, |(at, _)| at),
            };
            return;
        }
        let lines = kept.text.trim_end_matches('\n');
        let lines = vec![lines; times].join("\n");
        if text.len() == 0 {
            let (new, at) = match is_before {
                true => (format!("{lines}\n\n"), 0),
                false => (format!("\n{lines}\n"), 1),
            };
            hand.sheet.puts(0..0, &new);
            hand.at = hand.sheet.text().first_letter(at);
            return;
        }
        let end = text.line_end(hand.at);
        let begins = match is_before {
            true => {
                let start = text.line_start(hand.at);
                hand.sheet.puts(start..start, &format!("{lines}\n"));
                start
            }
            false => {
                hand.sheet.puts(end..end, &format!("\n{lines}"));
                end + 1
            }
        };
        hand.at = hand.sheet.text().first_letter(begins);
    }
}

fn shifts(place: Range<usize>, (is_in, times): (bool, usize), hand: &mut Hand<'_>) {
    let unit = hand.view.indent.repeat(times);
    let text = hand.sheet.text();
    let place = text.lines(place);
    let shifted = text.0[place.clone()].split('\n').map(|line| {
        if is_in {
            return match line.is_empty() {
                true => String::new(),
                false => format!("{unit}{line}"),
            };
        }
        let mut line = line;
        for _ in 0..times {
            line = outdented(line, hand.view.indent);
        }
        line.to_owned()
    });
    let shifted: Vec<String> = shifted.collect();
    let start = place.start;
    hand.sheet.puts(place, &shifted.join("\n"));
    hand.at = hand.sheet.text().first_letter(start);
}
