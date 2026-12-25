use ade_ui::toasts;
use gpui_kit::TestAppContext;

use crate::files_tree::{Yard, yard};
use crate::support::{frame, wait_until};
use crate::tongues::CRATE;

const TEXT: &str = "fn total() {}\nbad\n";

impl Yard<'_> {
    fn is_offered_remedies(&mut self) {
        self.presses("cmd-.");
        let page = self.page.clone();
        wait_until(self.cx, "the menu of remedies", |cx| {
            page.read_with(cx, |page, cx| {
                let field = page.front().unwrap().read(cx).field().unwrap();
                field.read(cx).code_action_menu_state().open
            })
        });
        frame(self.cx);
    }

    fn waits_for_the_text(&mut self, wanted: &str) {
        let page = self.page.clone();
        wait_until(self.cx, "the text", |cx| {
            page.read_with(cx, |page, cx| {
                let field = page.front().unwrap().read(cx).field().unwrap();
                *field.read(cx).text() == *wanted
            })
        });
    }
}

#[gpui_kit::test]
fn a_mistake_is_mended_by_a_fix_of_the_server(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server(TEXT);
    yard.waits_for_one_mistake();
    yard.presses("cmd-up down right");
    yard.is_offered_remedies();
    yard.presses("enter");
    yard.waits_for_the_text("fn total() {}\n");
    let undone = yard.page.clone();
    wait_until(yard.cx, "the way back", |cx| {
        undone.read_with(cx, |page, _| {
            let path = page.path_in_front().unwrap().to_owned();
            page.reason_of_the_sweep(&path).is_some()
        })
    });
    frame(yard.cx);
    yard.answers(0);
    yard.waits_for_the_text(TEXT);
}

#[gpui_kit::test]
fn a_command_changes_files_only_after_it_was_chosen(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn total() {}\n");
    yard.presses("cmd-up");
    yard.is_offered_remedies();
    yard.presses("down enter");
    yard.waits_for_the_text("fn TOTAL() {}\n");
    let told = yard.cx.update(|_, cx| toasts::shown(cx));
    assert!(told.is_empty(), "nothing went wrong");
}
