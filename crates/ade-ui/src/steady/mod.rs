mod rows;

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gpui_kit::{App, ListOffset, ListState, Pixels};

pub(crate) use rows::{Names, SteadyList, steady_list};

#[derive(Clone, Copy, Debug)]
struct Stood<K> {
    key: K,
    top: Pixels,
    bottom: Pixels,
}

#[derive(Debug)]
struct Stand<K> {
    rows: Vec<Stood<K>>,
    left_at: Option<ListOffset>,
    width: Pixels,
    wheeled: Pixels,
    is_by_hand: bool,
    is_shifted: bool,
    has_unready: bool,
}

impl<K> Default for Stand<K> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            left_at: None,
            width: Pixels::ZERO,
            wheeled: Pixels::ZERO,
            is_by_hand: false,
            is_shifted: false,
            has_unready: false,
        }
    }
}

impl<K: Copy> Stand<K> {
    fn holds(&self) -> bool {
        self.is_shifted || self.wheeled != Pixels::ZERO || self.is_by_hand && self.has_unready
    }

    fn due(&self) -> Vec<Stood<K>> {
        let moved = self.rows.iter().map(|row| Stood {
            top: row.top + self.wheeled,
            bottom: row.bottom + self.wheeled,
            ..*row
        });
        let (mut whole, cut): (Vec<_>, Vec<_>) = moved.partition(|row| row.top >= Pixels::ZERO);
        whole.extend(cut.into_iter().rev());
        whole
    }
}

pub(crate) struct Steady<K> {
    stand: Rc<RefCell<Stand<K>>>,
    unready: Rc<RefCell<HashSet<usize>>>,
}

impl<K> Clone for Steady<K> {
    fn clone(&self) -> Self {
        Self {
            stand: Rc::clone(&self.stand),
            unready: Rc::clone(&self.unready),
        }
    }
}

impl<K: Copy + 'static> Steady<K> {
    pub(crate) fn over(rows: &ListState, is_ready: impl Fn(&App) -> bool + 'static) -> Self {
        let unready = Rc::new(RefCell::new(HashSet::new()));
        let waits = Rc::clone(&unready);
        rows.set_item_measurement_readiness(move |ix, cx| {
            let is_ready = is_ready(cx);
            is_ready && !waits.borrow().contains(&ix)
        });
        Self {
            stand: Rc::default(),
            unready,
        }
    }

    pub(crate) fn waits_for(&self, ix: usize) {
        self.unready.borrow_mut().insert(ix);
    }

    pub(crate) fn lets_go(&self) {
        let mut stand = self.stand.borrow_mut();
        stand.left_at = None;
        stand.wheeled = Pixels::ZERO;
        stand.is_by_hand = false;
    }

    pub(crate) fn forgets(&self) {
        *self.stand.borrow_mut() = Stand::default();
    }

    pub(crate) fn shifts(&self, rows: &ListState, change: impl FnOnce(&ListState)) {
        let was_left = self.stand.borrow().left_at == Some(rows.logical_scroll_top());
        change(rows);
        if was_left {
            let mut stand = self.stand.borrow_mut();
            stand.left_at = Some(rows.logical_scroll_top());
            stand.is_shifted = true;
        }
    }

    pub(crate) fn rolls(&self, rows: &ListState, by: Pixels) {
        rows.scroll_by(-by);
        self.turned(rows, by);
    }

    fn turned(&self, rows: &ListState, by: Pixels) {
        if by == Pixels::ZERO {
            return;
        }
        let mut stand = self.stand.borrow_mut();
        stand.wheeled += by;
        stand.left_at = Some(rows.logical_scroll_top());
        stand.is_by_hand = true;
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    fn stand(rows: &[(u8, f32, f32)], wheeled: f32) -> Stand<u8> {
        Stand {
            rows: rows
                .iter()
                .map(|(key, top, bottom)| Stood {
                    key: *key,
                    top: px(*top),
                    bottom: px(*bottom),
                })
                .collect(),
            wheeled: px(wheeled),
            ..Stand::default()
        }
    }

    #[test]
    fn a_row_whose_top_stays_in_sight_is_held_first() {
        let rows = [(1, -400., 100.), (2, 100., 300.), (3, 300., 900.)];
        let order = |wheeled| -> Vec<u8> {
            let due = stand(&rows, wheeled).due();
            due.iter().map(|row| row.key).collect()
        };
        assert_eq!(order(30.), [2, 3, 1]);
        assert_eq!(order(-150.), [3, 2, 1], "the second one went over the top");
        assert_eq!(order(-900.), [3, 2, 1], "all went, the nearest is held");
    }

    #[test]
    fn nothing_is_held_while_nothing_moves() {
        assert!(!stand(&[(1, 0., 40.)], 0.).holds());
        assert!(stand(&[(1, 0., 40.)], -1.).holds());
        let waits = Stand::<u8> {
            has_unready: true,
            ..Stand::default()
        };
        assert!(!waits.holds(), "who was led to a row sees its beginning");
        let by_hand = Stand {
            is_by_hand: true,
            ..waits
        };
        assert!(by_hand.holds());
    }
}
