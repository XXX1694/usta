use std::fs;

use ade_ui::cockpit::CenterView;
use ade_ui::editor::desk::How;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext};

use crate::files_tree::{Yard, yard};
use crate::support::{cockpit, frame, wait_until};

impl Yard<'_> {
    fn label(&mut self, id: impl Into<ElementId>) -> Option<String> {
        let id = id.into();
        frame(self.cx);
        self.cx.update(|window, _| {
            let found = window.try_find(id)?;
            found.label().map(ToString::to_string)
        })
    }
}

#[gpui_kit::test]
fn a_text_that_is_not_saved_is_told_in_files_and_on_home(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["menu.js", "cart.js"]);
    let path = yard.path("menu.js");
    let row = ids::file_row(&path);
    yard.cx.update(|window, cx| {
        yard.page
            .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
    });
    frame(yard.cx);
    frame(yard.cx);
    assert_eq!(yard.label(row.clone()).as_deref(), Some("menu.js"));
    yard.types("mine");
    assert_eq!(
        yard.label(row.clone()).as_deref(),
        Some("menu.js, not saved")
    );
    let other = ids::file_row(&yard.path("cart.js"));
    assert_eq!(yard.label(other).as_deref(), Some("cart.js"));

    let view = cockpit(&yard.shell, yard.cx);
    view.update(yard.cx, |view, cx| view.show_home(cx));
    let told = yard.label(ids::HOME_UNSAVED);
    assert_eq!(told.as_deref(), Some("menu.js, not saved"));
    yard.cx
        .update(|window, cx| window.click(ids::HOME_UNSAVED, cx));
    frame(yard.cx);
    let shown = view.read_with(yard.cx, |view, _| view.view());
    assert_eq!(shown, CenterView::Code, "one click away");

    yard.cx.update(|window, cx| {
        yard.page
            .update(cx, |page, cx| page.save_by_key(window, cx));
    });
    wait_until(yard.cx, "the text to be saved", |_| {
        fs::read_to_string(&path).unwrap().contains("mine")
    });
    wait_until(yard.cx, "nothing to be left unsaved", |cx| {
        view.read_with(cx, |view, _| view.unsaved_files().is_empty())
    });
    assert_eq!(yard.label(row).as_deref(), Some("menu.js"));
    view.update(yard.cx, |view, cx| view.show_home(cx));
    assert_eq!(yard.label(ids::HOME_UNSAVED), None);
}
