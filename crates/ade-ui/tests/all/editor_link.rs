use std::fs;
use std::os::unix::fs::symlink;

use ade_ui::cockpit::FileMoved;
use ade_ui::editor::desk::How;
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;

use crate::files_tree::{Yard, yard};
use crate::support::kept::MENU;
use crate::support::{frame, wait_until};

impl Yard<'_> {
    fn looks_at(&mut self, name: &str) {
        let path = self.path(name);
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
        });
        frame(self.cx);
        frame(self.cx);
    }

    fn waits_for_one_tab(&mut self, name: &str) {
        let page = self.page.clone();
        let path = self.path(name);
        wait_until(self.cx, "one tab for both names", |cx| {
            page.read_with(cx, |page, _| {
                page.desk().tabs().len() == 1 && page.desk().front() == Some(path.as_path())
            })
        });
    }
}

#[gpui_kit::test]
fn a_file_and_a_link_to_it_have_one_tab_and_one_text(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["AGENTS.md"]);
    symlink("AGENTS.md", yard.path("CLAUDE.md")).unwrap();
    yard.looks_at("AGENTS.md");
    yard.cx.simulate_input("mine ");
    yard.looks_at("CLAUDE.md");
    yard.waits_for_one_tab("AGENTS.md");
    frame(yard.cx);
    yard.cx.simulate_input("too ");
    assert_eq!(yard.text(), "mine too text\n", "nothing of it is lost");

    yard.presses("cmd-s");
    let file = yard.path("AGENTS.md");
    wait_until(yard.cx, "the file", |_| {
        fs::read_to_string(&file).unwrap() == "mine too text\n"
    });
    assert!(yard.path("CLAUDE.md").is_symlink());
}

#[gpui_kit::test]
fn a_saved_file_that_was_deleted_does_not_come_back_by_habit(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["AGENTS.md"]);
    yard.looks_at("AGENTS.md");
    let file = yard.path("AGENTS.md");
    fs::remove_file(&file).unwrap();
    let front = yard
        .page
        .read_with(yard.cx, |page, _| page.front().cloned());
    let front = front.unwrap();
    front.update_in(yard.cx, |document, window, cx| document.looks(window, cx));
    wait_until(yard.cx, "the word that it is gone", |cx| {
        front.read_with(cx, |document, _| document.is_only_gone())
    });
    yard.presses("cmd-s");
    frame(yard.cx);
    assert!(!file.exists(), "the agent moved it, not the person");
    yard.cx.simulate_input("mine ");
    yard.presses("cmd-s");
    wait_until(yard.cx, "a text that was changed", |_| file.exists());
}

#[gpui_kit::test]
fn an_earlier_text_comes_back_from_the_past_versions(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["AGENTS.md"]);
    yard.looks_at("AGENTS.md");
    yard.cx.simulate_input("mine ");
    yard.presses("cmd-s");
    let file = yard.path("AGENTS.md");
    wait_until(yard.cx, "the file", |_| {
        fs::read_to_string(&file).unwrap() == "mine text\n"
    });
    let page = yard.page.clone();
    yard.cx.update(|window, cx| {
        page.update(cx, |page, cx| page.shows_past_versions(window, cx));
    });
    wait_until(yard.cx, "the versions", |cx| {
        cx.update(|window, cx| window.has_active_dialog(cx))
    });
    frame(yard.cx);
    yard.presses("enter");
    frame(yard.cx);
    assert_eq!(yard.text(), "text\n");
    yard.presses("cmd-z");
    assert_eq!(yard.text(), "mine text\n", "it is one step of the undo");
}

#[gpui_kit::test]
fn a_renamed_file_is_known_by_its_new_name(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["AGENTS.md"]);
    yard.looks_at("AGENTS.md");
    let (from, to) = (yard.path("AGENTS.md"), yard.path("NOTES.md"));
    fs::rename(&from, &to).unwrap();
    symlink("NOTES.md", yard.path("CLAUDE.md")).unwrap();
    let cockpit = yard
        .shell
        .read_with(yard.cx, |shell, _| shell.cockpit().clone());
    cockpit.update(yard.cx, |_, cx| cx.emit(FileMoved { from, to }));
    frame(yard.cx);
    frame(yard.cx);
    yard.cx.simulate_input("mine ");
    yard.looks_at("CLAUDE.md");
    frame(yard.cx);
    let tabs = yard
        .page
        .read_with(yard.cx, |page, _| page.desk().tabs().len());
    assert_eq!(tabs, 1, "one file has one tab and one text");
}

#[gpui_kit::test]
fn past_versions_is_in_the_tab_and_file_menus(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["AGENTS.md"]);
    yard.looks_at("AGENTS.md");
    yard.cx.simulate_input("mine ");
    yard.presses("cmd-s");
    let file = yard.path("AGENTS.md");
    wait_until(yard.cx, "the file", |_| {
        fs::read_to_string(&file).unwrap() == "mine text\n"
    });
    for (tongue, wanted) in [
        (Tongue::English, "Past versions of the file"),
        (Tongue::Russian, "Прошлые версии файла"),
    ] {
        let _here = here(tongue);
        for (target, item) in [(ids::code_tab_menu(&file), 0), (ids::file_row(&file), 2)] {
            yard.cx.update(|window, cx| window.right_click(target, cx));
            frame(yard.cx);
            let label = yard
                .cx
                .update(|window, _| window.within(MENU).find(item).label().map(str::to_owned));
            assert_eq!(label.as_deref(), Some(wanted), "{tongue:?}");
            yard.cx
                .update(|window, cx| window.within(MENU).click(item, cx));
            wait_until(yard.cx, "the versions dialog", |cx| {
                cx.update(|window, cx| window.has_active_dialog(cx))
            });
            yard.presses("escape");
            frame(yard.cx);
        }
    }
}
