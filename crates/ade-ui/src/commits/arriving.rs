use std::sync::Arc;
use std::time::Duration;

use gpui_kit::Pixels;

use super::shape::Shape;
use crate::motion::Edge;
use crate::tokens::commits::{JOINS, MEETS, MEETS_IN};
use crate::tokens::ease_out;

#[derive(Clone, Debug)]
pub(super) struct Arriving {
    rows: usize,
    edge: Edge,
    passed: Duration,
    before: Option<Arc<Shape>>,
}

impl Arriving {
    pub(super) const NOTHING: Self = Self {
        rows: 0,
        edge: Edge::WHOLE,
        passed: JOINS,
        before: None,
    };

    pub(super) fn new(rows: usize, edge: Edge, before: Arc<Shape>) -> Self {
        Self {
            rows,
            edge,
            before: Some(before),
            ..Self::NOTHING
        }
    }

    pub(super) fn since(self, passed: Duration) -> Self {
        Self { passed, ..self }
    }

    pub(super) fn joined(&self, at: usize) -> f32 {
        match at < self.rows {
            true => ease_out(self.passed.as_secs_f32() / JOINS.as_secs_f32()),
            false => 1.0,
        }
    }

    pub(super) fn ink_of_a_meeting(&self, at: usize) -> f32 {
        let met = self.passed.saturating_sub(MEETS);
        match at < self.rows {
            true => (met.as_secs_f32() / MEETS_IN.as_secs_f32()).min(1.0),
            false => 1.0,
        }
    }

    pub(super) fn ink_of(&self, at: usize) -> f32 {
        if at < self.rows { self.edge.words } else { 1.0 }
    }

    pub(super) fn top(&self, shape: &Shape, at: usize) -> Pixels {
        let top = shape.top(at);
        let Some(before) = self.before.as_ref().filter(|_| self.edge.opened < 1.0) else {
            return top;
        };
        let known = at.max(self.rows);
        let stood = before.top(known - self.rows);
        top + (stood - shape.top(known)) * (1.0 - self.edge.opened)
    }

    pub(super) fn late(&self, shape: &Shape) -> (Pixels, Pixels) {
        let by = |at: usize| shape.top(at) - self.top(shape, at);
        let (first, last) = (by(self.rows), by(shape.rows()));
        (first.min(last), first.max(last))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::commits::{NAMES, ROW};

    #[test]
    fn rows_leave_from_where_they_stood_also_when_a_name_goes_up() {
        let before = Arc::new(Shape::with_names(6, &[1]));
        let after = Shape::with_names(7, &[0]);
        let at_share = |opened| Edge {
            opened,
            words: opened,
        };
        let begins = Arriving::new(1, at_share(0.0), Arc::clone(&before));
        for at in 0..6 {
            assert_eq!(begins.top(&after, at + 1), before.top(at), "row {at}");
        }
        assert_eq!(begins.top(&after, 0), -(ROW + NAMES), "it waits above them");
        let half = Arriving::new(1, at_share(0.5), Arc::clone(&before));
        assert_eq!(half.top(&after, 1), (ROW + NAMES) / 2.);
        let settled = Arriving::new(1, Edge::WHOLE, before);
        for at in 0..7 {
            assert_eq!(settled.top(&after, at), after.top(at));
        }
        assert_eq!(settled.late(&after), (Pixels::ZERO, Pixels::ZERO));
        assert_eq!((settled.joined(0), settled.ink_of_a_meeting(0)), (1.0, 1.0));
        assert_eq!(begins.late(&after), (ROW.px(), (ROW + NAMES).px()));
    }

    #[test]
    fn a_merge_is_drawn_before_it_meets() {
        let shape = Arc::new(Shape::with_names(6, &[]));
        let comes = Arriving::new(1, Edge::WHOLE, shape);
        let after = |millis| comes.clone().since(Duration::from_millis(millis));
        assert_eq!(after(0).joined(0), 0.0);
        assert!(after(200).joined(0) > 0.5);
        assert_eq!(after(200).ink_of_a_meeting(0), 0.0, "the line comes first");
        assert_eq!(
            (after(340).joined(0), after(340).ink_of_a_meeting(0)),
            (1.0, 1.0)
        );
        assert_eq!(
            (after(0).joined(1), after(0).ink_of_a_meeting(1)),
            (1.0, 1.0)
        );
    }
}
