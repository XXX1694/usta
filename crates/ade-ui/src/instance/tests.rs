use std::cell::Cell;
use std::fs::TryLockError;

use super::{LOOKS_AGAIN, asked_more_than_once};

#[test]
fn a_lock_that_reads_as_held_for_a_moment_is_asked_again() {
    let (asked, waited) = (Cell::new(0), Cell::new(0));
    let held_for_three_looks = || {
        asked.set(asked.get() + 1);
        match asked.get() {
            1..=3 => Err(TryLockError::WouldBlock),
            _ => Ok(()),
        }
    };

    let let_in = asked_more_than_once(held_for_three_looks, || waited.set(waited.get() + 1));

    assert!(let_in.is_ok(), "{let_in:?}");
    assert_eq!((asked.get(), waited.get()), (4, 3));
}

#[test]
fn a_lock_another_usta_keeps_is_given_up_after_a_moment() {
    let asked = Cell::new(0);
    let held = || {
        asked.set(asked.get() + 1);
        Err(TryLockError::WouldBlock)
    };

    let refused = asked_more_than_once(held, || {});

    assert!(matches!(refused, Err(TryLockError::WouldBlock)));
    assert_eq!(asked.get(), LOOKS_AGAIN + 1, "and not for ever");
}
