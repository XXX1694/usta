use std::sync::Arc;

use gpui_kit::Pixels;

use super::shape::Shape;

#[derive(Clone, Debug)]
pub(super) struct Arriving {
    rows: usize,
    share: f32,
    before: Option<Arc<Shape>>,
}

impl Arriving {
    pub(super) const NOTHING: Self = Self {
        rows: 0,
        share: 1.0,
        before: None,
    };

    pub(super) fn new(rows: usize, share: f32, before: Arc<Shape>) -> Self {
        Self {
            rows,
            share,
            before: Some(before),
        }
    }

    pub(super) fn ink_of(&self, at: usize) -> f32 {
        if at < self.rows { self.share } else { 1.0 }
    }

    pub(super) fn top(&self, shape: &Shape, at: usize) -> Pixels {
        let top = shape.top(at);
        let Some(before) = self.before.as_ref().filter(|_| self.share < 1.0) else {
            return top;
        };
        let known = at.max(self.rows);
        let stood = before.top(known - self.rows);
        top + (stood - shape.top(known)) * (1.0 - self.share)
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
        let begins = Arriving::new(1, 0.0, Arc::clone(&before));
        for at in 0..6 {
            assert_eq!(begins.top(&after, at + 1), before.top(at), "row {at}");
        }
        assert_eq!(begins.top(&after, 0), -(ROW + NAMES), "it waits above them");
        let half = Arriving::new(1, 0.5, Arc::clone(&before));
        assert_eq!(half.top(&after, 1), (ROW + NAMES) / 2.);
        let settled = Arriving::new(1, 1.0, before);
        for at in 0..7 {
            assert_eq!(settled.top(&after, at), after.top(at));
        }
        assert_eq!(settled.late(&after), (Pixels::ZERO, Pixels::ZERO));
        assert_eq!(begins.late(&after), (ROW, ROW + NAMES));
    }
}
