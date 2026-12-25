use ade_files::{Span, Spans};
use ade_ui::editor::tongue::Mending;
use ade_ui::{ids, toasts};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, px};

use crate::files_tree::{Yard, yard};
use crate::support::{frame, wait_until};
use crate::tongues::CRATE;

const TEXT: &str = "fn total() {}\nbad\n";

impl Yard<'_> {
    fn is_offered_remedies(&mut self) {
        self.presses("cmd-.");
        let page = self.page.clone();
        wait_until(self.cx, "the menu of remedies", |cx| {
            page.read_with(cx, |page, _| page.mending().is_some())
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

#[gpui_kit::test]
fn a_fix_that_was_counted_on_an_earlier_text_changes_nothing(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server(TEXT);
    yard.waits_for_one_mistake();
    yard.presses("cmd-up down right");
    yard.is_offered_remedies();
    yard.cx.update(|window, cx| window.press("enter", cx));
    let his = Span {
        old: 0..0,
        new: "// his\n".to_owned(),
    };
    let edits = Spans::new(vec![his], TEXT).unwrap();
    let front = yard
        .page
        .read_with(yard.cx, |page, _| page.front().cloned());
    front.unwrap().update_in(yard.cx, |document, window, cx| {
        document.replaces(&edits, window, cx);
    });
    wait_until(yard.cx, "the word that nothing was done", |cx| {
        !cx.update(|_, cx| toasts::shown(cx)).is_empty()
    });
    assert_eq!(yard.text(), "// his\nfn total() {}\nbad\n");
}

#[gpui_kit::test]
fn the_menu_of_remedies_is_walked_shut_and_forgets_itself(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server(TEXT);
    yard.waits_for_one_mistake();
    yard.presses("cmd-up down right");
    yard.is_offered_remedies();
    let at = |yard: &Yard<'_>| {
        yard.page
            .read_with(yard.cx, |page, _| page.mending().map(Mending::at))
    };
    let count = yard.page.read_with(yard.cx, |page, _| {
        page.mending().map(|mending| mending.titles().len())
    });
    let last = count.unwrap() - 1;
    yard.presses("up");
    assert_eq!(at(&yard), Some(last));
    yard.presses("down");
    assert_eq!(at(&yard), Some(0));
    let bounds = yard
        .cx
        .update(|window, _| window.find(ids::CODE_REMEDIES).bounds());
    assert!(bounds.size.width < px(480.), "as wide as its words");
    yard.presses("escape");
    assert_eq!(at(&yard), None);
    assert_eq!(yard.text(), TEXT);
    yard.is_offered_remedies();
    yard.presses("left");
    frame(yard.cx);
    assert_eq!(at(&yard), None, "it was about another place");
}
