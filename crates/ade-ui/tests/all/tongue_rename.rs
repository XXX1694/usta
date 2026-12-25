use std::fs;
use std::path::Path;

use ade_ui::editor::reasons::Reason;
use gpui_kit::TestAppContext;

use crate::files_tree::{Yard, yard};
use crate::support::{frame, wait_until};
use crate::tongues::CRATE;

impl Yard<'_> {
    fn sweep(&self) -> Option<Reason> {
        let path = self.path("src/total.rs");
        self.page
            .read_with(self.cx, |page, _| page.reason_of_the_sweep(&path))
    }

    fn waits_for_the_sweep(&mut self) {
        let (page, path) = (self.page.clone(), self.path("src/total.rs"));
        wait_until(self.cx, "the count of what changed", |cx| {
            page.read_with(cx, |page, _| page.reason_of_the_sweep(&path).is_some())
        });
    }

    fn knows_of_another(&self, other: &Path) {
        let address = ade_lsp::uri::of(other);
        fs::write(self.room.path().join("other"), address).unwrap();
    }
}

#[gpui_kit::test]
fn a_symbol_is_renamed_where_it_stands(cx: &mut TestAppContext) {
    const TWO: &str = "fn total() {}\nfn rate() { total() }\n";
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server(TWO);
    yard.presses("cmd-up right right right");
    yard.presses("f2");
    frame(yard.cx);
    yard.cx.simulate_input("sum");
    yard.presses("enter");
    let page = yard.page.clone();
    wait_until(yard.cx, "the new name", |cx| {
        page.read_with(cx, |page, _| page.renaming().is_none())
    });
    let renamed = "fn sum() {}\nfn rate() { sum() }\n";
    assert_eq!(yard.text(), renamed);
    let path = yard.path("src/total.rs");
    wait_until(yard.cx, "the file on the disk", |_| {
        fs::read_to_string(&path).unwrap() == renamed
    });
    let swept = Reason::Swept {
        places: 2,
        files: 1,
    };
    yard.waits_for_the_sweep();
    assert_eq!(yard.sweep(), Some(swept));
    frame(yard.cx);
    yard.answers(0);
    assert_eq!(yard.text(), TWO, "all of it at once");
    assert_eq!(yard.sweep(), None);
}

#[gpui_kit::test]
fn a_symbol_of_two_files_is_shown_before_it_is_renamed(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["Cargo.toml", "src/total.rs", "src/other.rs"]);
    let other = yard.path("src/other.rs");
    fs::write(&other, "total();\n").unwrap();
    yard.knows_of_another(&other);
    yard.has_a_ready_server("fn total() {}\n");
    yard.presses("cmd-up right right right");
    yard.presses("f2");
    frame(yard.cx);
    yard.cx.simulate_input("sum");
    yard.presses("enter");
    let page = yard.page.clone();
    wait_until(yard.cx, "the files", |cx| {
        page.read_with(cx, |page, _| {
            page.renaming().is_some_and(|it| it.sweeps().len() == 2)
        })
    });
    assert_eq!(fs::read_to_string(&other).unwrap(), "total();\n", "not yet");
    frame(yard.cx);
    yard.presses("enter");
    wait_until(yard.cx, "the other file", |_| {
        fs::read_to_string(&other).unwrap() == "sum();\n"
    });
    assert_eq!(yard.text(), "fn sum() {}\n");
    yard.waits_for_the_sweep();
    frame(yard.cx);
    yard.answers(0);
    wait_until(yard.cx, "the other file as it was", |_| {
        fs::read_to_string(&other).unwrap() == "total();\n"
    });
    assert_eq!(yard.text(), "fn total() {}\n");
}

#[gpui_kit::test]
fn a_file_is_formatted_by_its_server(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn  a()  {}\n");
    yard.page
        .update_in(yard.cx, |page, window, cx| page.forms(window, cx));
    let page = yard.page.clone();
    wait_until(yard.cx, "the form", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            *field.read(cx).text() == *"fn a() {}\n"
        })
    });
}

#[gpui_kit::test]
fn a_file_is_formatted_on_save_only_when_it_was_asked_for(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn  a() {}\n");
    let path = yard.path("src/total.rs");
    let save = |yard: &mut Yard<'_>, typed: &str, wanted: &str| {
        yard.presses("cmd-up");
        yard.cx.simulate_input(typed);
        yard.presses("cmd-s");
        wait_until(yard.cx, "the file on the disk", |_| {
            fs::read_to_string(&path).unwrap() == wanted
        });
    };
    save(&mut yard, "//  1\n", "//  1\nfn  a() {}\n");
    yard.page.update_in(yard.cx, |page, window, cx| {
        page.turns_the_form_on_save(window, cx);
    });
    save(&mut yard, "//  2\n", "// 2\n// 1\nfn a() {}\n");
    yard.page.update_in(yard.cx, |page, window, cx| {
        page.turns_the_form_on_save(window, cx);
    });
    save(&mut yard, "//  3\n", "//  3\n// 2\n// 1\nfn a() {}\n");
}

#[gpui_kit::test]
fn the_search_does_not_undo_a_rename(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn total() {}\n");
    yard.presses("cmd-up right right right");
    yard.presses("f2");
    frame(yard.cx);
    yard.cx.simulate_input("sum");
    yard.presses("enter");
    yard.waits_for_the_sweep();
    yard.presses("cmd-shift-f");
    frame(yard.cx);
    yard.cx.simulate_input("fn");
    yard.presses("enter cmd-z");
    let path = yard.path("src/total.rs");
    let text = yard.page.read_with(yard.cx, |page, cx| {
        let field = page.document(&path).unwrap().read(cx).field().unwrap();
        field.read(cx).text().to_string()
    });
    assert_eq!(text, "fn sum() {}\n");
    assert!(
        yard.sweep().is_some(),
        "it can still be undone in its place"
    );
}
