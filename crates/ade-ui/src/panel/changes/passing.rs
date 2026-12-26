use std::time::{Duration, Instant};

use ade_core::SessionId;
use gpui_kit::App;

use crate::motion::{Edge, now, turned_at};
use crate::tokens::motion::{LEAVES, OPENS};

pub(super) struct Passing<T> {
    shown: Option<(SessionId, T)>,
    before: Option<T>,
    since: Option<Instant>,
}

pub(super) struct Passage<'a, T> {
    pub(super) before: Option<&'a T>,
    pub(super) passed: Option<Duration>,
}

impl<T> Default for Passing<T> {
    fn default() -> Self {
        Self {
            shown: None,
            before: None,
            since: None,
        }
    }
}

impl<T: PartialEq> Passing<T> {
    pub(super) fn comes_to(&mut self, session: SessionId, next: T, at: Instant) {
        let was = self.shown.take();
        let was = was.filter(|(known, _)| *known == session);
        match was {
            Some((_, was)) if was == next => {}
            Some((_, was)) => {
                self.before = Some(was);
                self.since = Some(at);
            }
            None => {
                self.before = None;
                self.since = None;
            }
        }
        self.shown = Some((session, next));
    }

    pub(super) fn is_another(&self, session: SessionId, next: &T) -> bool {
        let shown = self.shown.as_ref();
        shown.is_none_or(|(known, shown)| *known != session || shown != next)
    }

    pub(super) fn is_new_here(&mut self) {
        *self = Self::default();
    }

    pub(super) fn passage(&self, cx: &App) -> Passage<'_, T> {
        let since = self.since.filter(|_| !cx.reduce_motion());
        let passed = since.map(|since| now(cx).saturating_duration_since(since));
        let passed = passed.filter(|passed| *passed < OPENS);
        Passage {
            before: self.before.as_ref().filter(|_| passed.is_some()),
            passed,
        }
    }
}

#[derive(Default)]
pub(super) struct Fold {
    shown: Option<(SessionId, bool)>,
    since: Option<Instant>,
}

impl Fold {
    pub(super) fn turns(&mut self, session: SessionId, open: bool, at: Instant) {
        match self.shown {
            Some((known, was)) if known == session => {
                if was != open {
                    self.since = Some(turned_at(open, self.since, at));
                }
            }
            _ => self.since = None,
        }
        self.shown = Some((session, open));
    }

    pub(super) fn is_new_here(&mut self) {
        *self = Self::default();
    }

    pub(super) fn was_open(&self, session: SessionId) -> bool {
        self.shown == Some((session, true))
    }

    fn is_open(&self) -> bool {
        self.shown.is_some_and(|(_, open)| open)
    }

    pub(super) fn edge(&self, cx: &App) -> Edge {
        let since = self.since.filter(|_| !cx.reduce_motion());
        Edge::at(self.is_open(), since, now(cx))
    }

    pub(super) fn leaves(&self, cx: &App) -> Edge {
        match self.is_open() {
            true => Edge::WHOLE,
            false => self.edge(cx),
        }
    }

    pub(super) fn moves(&self, cx: &App) -> bool {
        let rests = if self.is_open() { OPENS } else { LEAVES };
        let passed = self
            .since
            .map(|since| now(cx).saturating_duration_since(since));
        !cx.reduce_motion() && passed.is_some_and(|passed| passed < rests)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_change_that_is_seen_moves() {
        let (one, other) = (SessionId::new(), SessionId::new());
        let begun = Instant::now();
        let later = begun + Duration::from_millis(40);
        let mut road = Passing::default();
        road.comes_to(one, 0, begun);
        road.comes_to(one, 0, later);
        assert_eq!((road.before, road.since), (None, None), "it stands");
        road.comes_to(one, 1, later);
        assert_eq!((road.before, road.since), (Some(0), Some(later)));
        road.comes_to(other, 3, later);
        assert_eq!((road.before, road.since), (None, None), "another session");
        road.is_new_here();
        road.comes_to(other, 2, later);
        assert_eq!(road.since, None, "nobody saw it change");
    }

    #[test]
    fn a_fold_goes_on_from_where_it_turned() {
        let one = SessionId::new();
        let begun = Instant::now();
        let mut fold = Fold::default();
        fold.turns(one, true, begun);
        assert_eq!(fold.since, None);
        fold.turns(one, false, begun);
        let half = begun + Duration::from_millis(80);
        let before = Edge::at(false, fold.since, half).opened;
        fold.turns(one, true, half);
        let after = Edge::at(true, fold.since, half).opened;
        assert!((before - after).abs() < 0.01, "{before} and {after}");
    }
}
