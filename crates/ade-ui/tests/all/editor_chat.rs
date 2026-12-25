use std::fs;

use ade_core::enclosed::enclose;
use ade_files::link::places;
use ade_ui::editor::desk::How;
use gpui_kit::{Focusable as _, TestAppContext};

use crate::files_tree::{Yard, yard};
use crate::support::{frame, wait_until};

const SHOP: [&str; 3] = ["lib/total.dart", ".env", "README.md"];
const TOTAL: &str = "one\ntwo\nthree\nfour\n";

impl Yard<'_> {
    pub fn reads(&mut self, name: &str) {
        let path = self.path(name);
        fs::write(&path, TOTAL).unwrap();
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
        });
        frame(self.cx);
        frame(self.cx);
    }

    pub fn shows_the_chat(&self) -> bool {
        self.shell.read_with(self.cx, |shell, cx| {
            let cockpit = shell.cockpit().read(cx);
            cockpit.shown_session().is_some()
        })
    }

    fn message(&mut self) -> String {
        frame(self.cx);
        self.shell
            .read_with(self.cx, |shell, cx| shell.session().read(cx).message(cx))
    }
}

#[gpui_kit::test]
fn chosen_lines_go_to_the_message_field(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads("lib/total.dart");
    yard.presses("cmd-up down shift-down shift-down cmd-l");
    let first = "lib/total.dart#L2-3";
    assert_eq!(yard.message(), enclose("", [first]));
    assert!(yard.shows_the_chat());
    yard.reads("lib/total.dart");
    yard.presses("cmd-up shift-end cmd-l");
    let both = enclose("", [first, "lib/total.dart#L1"]);
    assert_eq!(yard.message(), both, "the second beside the first");
    yard.reads("lib/total.dart");
    yard.presses("cmd-up shift-end cmd-l");
    assert_eq!(yard.message(), both, "the same is not given twice");
}

#[gpui_kit::test]
fn nothing_chosen_only_leads_to_the_field(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads("lib/total.dart");
    yard.presses("cmd-up cmd-l");
    assert_eq!(yard.message(), "");
    assert!(yard.shows_the_chat());
    frame(yard.cx);
    let composer = yard.shell.read_with(yard.cx, |shell, cx| {
        shell.session().read(cx).composer().clone()
    });
    let page = yard.page.clone();
    let cockpit = yard
        .shell
        .read_with(yard.cx, |shell, _| shell.cockpit().clone());
    yard.cx.update(|window, cx| {
        let wanted = composer.read(cx).focus_handle(cx);
        let field = page.read(cx).front().unwrap().read(cx).field().unwrap();
        let field = field.read(cx).focus_handle(cx);
        let view = cockpit.read(cx).view();
        assert!(
            wanted.is_focused(window),
            "{:?} has it, the composer is {wanted:?}, the code {field:?}, {view:?}",
            window.focused(cx)
        );
    });
}

#[gpui_kit::test]
fn of_a_private_file_only_the_path_is_given(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads(".env");
    yard.presses("cmd-up shift-down cmd-l");
    assert_eq!(yard.message(), enclose("", [".env"]));
}

#[gpui_kit::test]
fn a_place_that_the_agent_told_opens_at_its_line(cx: &mut TestAppContext) {
    let yard = yard(cx, &SHOP);
    fs::write(yard.path("lib/total.dart"), TOTAL).unwrap();
    let cockpit = yard
        .shell
        .read_with(yard.cx, |shell, _| shell.cockpit().clone());
    let place = places("lib/total.dart:3:2").remove(0);
    let session = yard.session.id;
    cockpit.update(yard.cx, |cockpit, cx| {
        cockpit.open_told_place(session, &place, cx);
    });
    let page = yard.page.clone();
    wait_until(yard.cx, "the file at its line", |cx| {
        page.read_with(cx, |page, cx| {
            let front = page.front().map(|front| front.read(cx));
            let field = front.and_then(|front| front.field());
            field.is_some_and(|field| field.read(cx).cursor() == 9)
        })
    });
}
