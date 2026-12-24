use std::cell::Cell;

use gpui_kit::{Global, TestAppContext};

use crate::support::open;

thread_local! {
    static OPEN: Cell<usize> = const { Cell::new(0) };
}

struct Counted;

impl Global for Counted {}

impl Drop for Counted {
    fn drop(&mut self) {
        OPEN.set(OPEN.get() - 1);
    }
}

#[gpui_kit::test]
fn a_window_opens(cx: &mut TestAppContext) {
    OPEN.set(OPEN.get() + 1);
    cx.update(|cx| cx.set_global(Counted));
    open(cx, None);
    assert_eq!(OPEN.get(), 1);
}

#[test]
fn a_window_is_closed_with_its_test() {
    a_window_opens();
    assert_eq!(OPEN.get(), 0, "its terminals and files stay open");
}
