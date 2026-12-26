use crate::key::Key;
use crate::vim::{Hand, Mode, Vim};

#[derive(Clone, Debug, Default)]
pub(crate) struct Inserting {
    from: usize,
    times: usize,
    before_each: String,
    blank_before: usize,
}

impl Inserting {
    pub(crate) fn is_moved(&mut self, to: usize) {
        *self = Self {
            from: to,
            times: 1,
            ..Self::default()
        };
    }

    pub(crate) fn is_carried(&mut self, carry: impl Fn(usize) -> usize) {
        self.from = carry(self.from);
    }

    pub(crate) fn on_a_new_line(mut self, indent: &str) -> Self {
        self.before_each = format!("\n{indent}");
        self.blank_before = indent.len();
        self
    }

    pub(crate) fn after_a_blank(mut self, blank: usize) -> Self {
        self.blank_before = blank;
        self
    }

    pub(crate) fn at(from: usize, times: usize) -> Self {
        Self {
            from,
            times: times.max(1),
            ..Self::default()
        }
    }
}

impl Vim {
    pub(crate) fn enters_the_text(&mut self, inserting: Inserting, hand: &mut Hand<'_>) {
        hand.at = inserting.from;
        self.mode = Mode::Insert;
        self.inserting = Some(inserting);
    }

    pub(crate) fn inserts(&mut self, key: Key, hand: &mut Hand<'_>) -> bool {
        let is_the_end = matches!(key, Key::Esc | Key::Ctrl('[' | 'c'));
        if is_the_end {
            let typed = self.leaves_the_text(hand);
            if let Some(last) = &mut self.last {
                last.inserted = Some(typed);
            }
        }
        is_the_end
    }

    pub(crate) fn leaves_the_text(&mut self, hand: &mut Hand<'_>) -> String {
        self.mode = Mode::Normal;
        let Some(inserting) = self.inserting.take() else {
            return String::new();
        };
        let from = inserting.from.min(hand.sheet.text().len());
        let typed = hand.sheet.text().0.get(from..hand.at).unwrap_or_default();
        let typed = typed.to_owned();
        if typed.is_empty() && inserting.blank_before > 0 && hand.at == from {
            let blank = from - inserting.blank_before..from;
            hand.at = blank.start;
            hand.sheet.puts(blank, "");
        }
        if !typed.is_empty() {
            let more = format!("{}{typed}", inserting.before_each);
            for _ in 1..inserting.times {
                hand.sheet.puts(hand.at..hand.at, &more);
                hand.at += more.len();
            }
        }
        let text = hand.sheet.text();
        let before = text.before(hand.at);
        if let Some((before, _)) = before.filter(|(_, letter)| *letter != '\n') {
            hand.at = before;
        }
        typed
    }
}
