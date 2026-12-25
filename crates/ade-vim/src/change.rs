use crate::key::Key;
use crate::normal::Pending;
use crate::text::Text;
use crate::vim::{Hand, Mode, Vim};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    Lines(usize),
    Letters(usize),
    Across { lines: usize, column: usize },
}

#[derive(Clone, Debug)]
pub(crate) struct Change {
    keys: Vec<Key>,
    count: Option<usize>,
    shape: Option<Shape>,
    pub(crate) inserted: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Recording {
    keys: Vec<Key>,
    shape: Option<Shape>,
    has_changed: bool,
    is_playing: bool,
}

impl Shape {
    pub(crate) fn of(text: Text<'_>, mode: Mode, (start, last): (usize, usize)) -> Self {
        let lines = text.0[start..last].matches('\n').count();
        match (mode, lines) {
            (Mode::VisualLines, lines) => Shape::Lines(lines + 1),
            (_, 0) => Shape::Letters(text.0[start..last].chars().count()),
            (_, lines) => Shape::Across {
                lines,
                column: text.column(last),
            },
        }
    }

    fn end_from(self, text: Text<'_>, at: usize) -> usize {
        let below = |lines: usize| {
            let mut line = text.line_start(at);
            for _ in 0..lines {
                line = text.next_line(line).unwrap_or(line);
            }
            line
        };
        match self {
            Shape::Lines(lines) => below(lines - 1),
            Shape::Letters(letters) => {
                let end = text.line_end(at);
                let mut to = at;
                for _ in 0..letters {
                    to = text.after(to).min(end);
                }
                text.stays(to)
            }
            Shape::Across { lines, column } => text.stays(text.at_column(below(lines), column)),
        }
    }
}

impl Recording {
    pub(crate) fn hears(&mut self, key: Key) {
        self.keys.push(key);
    }

    pub(crate) fn takes_back_the_digit(&mut self) {
        if !self.is_playing {
            self.keys.pop();
        }
    }

    pub(crate) fn ends_with(&mut self, key: Key) {
        self.keys.pop();
        self.keys.push(key);
    }

    pub(crate) fn changes(&mut self) {
        self.has_changed = true;
    }

    pub(crate) fn is_over(&mut self, shape: Shape) {
        self.shape = Some(shape);
    }

    pub(crate) fn forgets(&mut self) {
        self.keys.clear();
        self.shape = None;
        self.has_changed = false;
    }

    pub(crate) fn is_playing(&self) -> bool {
        self.is_playing
    }
}

impl Vim {
    pub(crate) fn ends_the_command(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        if self.recording.is_playing {
            return;
        }
        if self.recording.has_changed || self.mode == Mode::Insert {
            self.last = Some(Change {
                keys: std::mem::take(&mut self.recording.keys),
                count: pending.times(),
                shape: self.recording.shape,
                inserted: None,
            });
        }
        self.recording.forgets();
    }

    pub(crate) fn repeats(&mut self, count: Option<usize>, hand: &mut Hand<'_>) {
        let Some(mut last) = self.last.clone() else {
            return;
        };
        last.count = count.or(last.count);
        self.recording.is_playing = true;
        self.pending = Pending::counted(last.count);
        if let Some(shape) = last.shape {
            self.mode = match shape {
                Shape::Lines(_) => Mode::VisualLines,
                _ => Mode::Visual,
            };
            self.anchor = hand.at;
            hand.at = shape.end_from(hand.sheet.text(), hand.at);
        }
        for key in last.keys.clone() {
            self.obeys(key, hand);
        }
        if self.mode == Mode::Insert {
            let inserted = last.inserted.clone().unwrap_or_default();
            hand.sheet.puts(hand.at..hand.at, &inserted);
            hand.at += inserted.len();
            self.leaves_the_text(hand);
        }
        self.recording.is_playing = false;
        self.recording.forgets();
        self.last = Some(last);
    }
}
