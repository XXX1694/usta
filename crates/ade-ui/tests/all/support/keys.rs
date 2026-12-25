use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, VisualTestContext};

use super::{cockpit, frame};

const MOST_STOPS: usize = 60;
pub const ALL_OF_IT: &str = "secondary-a";

pub fn bind(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Entity<Cockpit> {
    let bound = shell.clone();
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&bound, window, cx);
    });
    cockpit(shell, cx)
}

pub fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.update(|window, cx| window.press(keys, cx));
    frame(cx);
}

pub fn onto_the_search_row(cx: &mut VisualTestContext) {
    for _ in 0..MOST_STOPS {
        if has_focus(cx, ids::SIDEBAR_SEARCH) {
            return;
        }
        press(cx, "tab");
    }
    panic!("Tab never comes to the search row");
}

pub fn has_focus(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| {
        window
            .try_find(id)
            .is_some_and(|found| found.focused() == Some(true))
    })
}
