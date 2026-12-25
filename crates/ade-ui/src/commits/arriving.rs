use std::sync::Arc;

use gpui_kit::Pixels;

use super::shape::Shape;
use crate::motion::Edge;

#[derive(Clone, Debug)]
pub(super) struct Arriving {
    rows: usize,
    edge: Edge,
    before: Option<Arc<Shape>>,
}

impl Arriving {
    pub(super) const NOTHING: Self = Self {
        rows: 0,
        edge: Edge::WHOLE,
        before: None,
    };

    pub(super) fn new(rows: usize, edge: Edge, before: Arc<Shape>) -> Self {
        Self {
            rows,
            edge,
            before: Some(before),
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
        assert_eq!(begins.late(&after), (ROW.px(), (ROW + NAMES).px()));
    }
}
