use std::collections::HashMap;
use std::time::Instant;

use gpui_kit::{App, Window};

use super::plan::Key;
use super::words::Urgent;
use crate::motion::{Edge, turned_at};
use crate::tokens::motion::LEAVES;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Opening {
    open: bool,
    since: Option<Instant>,
}

impl Opening {
    pub(super) fn standing(open: bool) -> Self {
        Self { open, since: None }
    }

    pub(super) fn turn(&mut self, open: bool, at: Instant) {
        if self.open != open {
            self.since = Some(turned_at(open, self.since, at));
            self.open = open;
        }
    }

    pub(super) fn edge(self, window: &Window, cx: &App) -> Edge {
        Edge::shown(self.open, self.since, window, cx)
    }

    fn is_gone(self, at: Instant) -> bool {
        let went = |since: Instant| at.saturating_duration_since(since) >= LEAVES;
        !self.open && self.since.is_none_or(went)
    }
}

#[derive(Default)]
pub(super) struct Told {
    lines: HashMap<Key, (Urgent, Opening)>,
    is_known: bool,
}

impl Told {
    pub(super) fn forget(&mut self) {
        *self = Self::default();
    }

    pub(super) fn meet(&mut self, now: Vec<(Key, Urgent)>, at: Instant) {
        let is_first_look = !std::mem::replace(&mut self.is_known, true);
        for (key, (_, opening)) in &mut self.lines {
            if !now.iter().any(|(told, _)| told == key) {
                opening.turn(false, at);
            }
        }
        for (key, urgent) in now {
            let line = self.lines.entry(key).or_insert_with(|| {
                let opening = Opening::standing(is_first_look);
                (urgent.clone(), opening)
            });
            line.0 = urgent;
            line.1.turn(true, at);
        }
        self.lines.retain(|_, (_, opening)| !opening.is_gone(at));
    }

    pub(super) fn of(&self, key: Key) -> Option<&(Urgent, Opening)> {
        self.lines.get(&key)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn asked() -> Urgent {
        Urgent {
            told: "Wants to run".to_owned(),
            command: Some("ls".to_owned()),
            next: None,
            is_asked: true,
        }
    }

    #[test]
    fn a_question_that_was_there_stands_and_a_new_one_opens() {
        let at = Instant::now();
        let mut told = Told::default();
        told.meet(vec![(None, asked())], at);
        let since = |told: &Told| told.of(None).map(|(_, opening)| opening.since);
        assert_eq!(since(&told), Some(None));
        let mut told = Told::default();
        told.meet(Vec::new(), at);
        told.meet(vec![(None, asked())], at);
        assert_eq!(since(&told), Some(Some(at)));
    }

    #[test]
    fn an_answered_question_keeps_its_words_until_its_line_has_closed() {
        let at = Instant::now();
        let mut told = Told::default();
        told.meet(vec![(None, asked())], at);
        told.meet(Vec::new(), at);
        assert_eq!(
            told.of(None).map(|(urgent, _)| urgent.clone()),
            Some(asked())
        );
        told.meet(Vec::new(), at + LEAVES + Duration::from_millis(1));
        assert!(told.of(None).is_none());
    }
}
