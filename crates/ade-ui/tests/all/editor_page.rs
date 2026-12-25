use std::fs;
use std::path::{Path, PathBuf};

use ade_ui::cockpit::{CenterView, Cockpit};
use ade_ui::editor::desk::How;
use ade_ui::editor::page::CodePage;
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::support::{cockpit, feed, frame, open, open_session, world};

pub struct Bench<'a> {
    pub room: TempDir,
    pub cockpit: Entity<Cockpit>,
    pub page: Entity<CodePage>,
    pub cx: &'a mut VisualTestContext,
}

pub fn bench(cx: &mut TestAppContext) -> (Entity<Shell>, Bench<'_>) {
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    let room = tempfile::tempdir().unwrap();
    let cockpit = cockpit(&shell, cx);
    let page = shell.read_with(cx, |shell, _| shell.code().clone());
    let home = room.path().join("data");
    cx.update(|window, cx| {
        page.update(cx, |page, cx| page.keeps_at(&home, window, cx));
    });
    frame(cx);
    let bench = Bench {
        room,
        cockpit,
        page,
        cx,
    };
    (shell, bench)
}

impl Bench<'_> {
    pub fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.room.path().join(name);
        fs::write(&path, text).unwrap();
        path
    }

    pub fn opens(&mut self, path: &Path) {
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(path, How::ToStay, window, cx));
        });
        frame(self.cx);
        frame(self.cx);
    }

    pub fn presses(&mut self, keys: &str) {
        self.cx.update(|window, cx| window.press(keys, cx));
        frame(self.cx);
        frame(self.cx);
    }

    pub fn view(&self) -> CenterView {
        self.cockpit.read_with(self.cx, |cockpit, _| cockpit.view())
    }

    pub fn front(&self) -> Option<PathBuf> {
        self.page.read_with(self.cx, |page, _| {
            page.desk().front().map(|front| front.to_owned())
        })
    }

    pub fn sees(&mut self, id: &'static str) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }
}

#[gpui_kit::test]
fn a_file_is_opened_edited_saved_and_closed_by_the_keyboard(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.dart", "one\ntwo\n");
    bench.opens(&path);
    assert_eq!(bench.view(), CenterView::Code);
    bench.cx.simulate_input("mine ");
    frame(bench.cx);
    bench.presses("cmd-s");
    assert_eq!(fs::read_to_string(&path).unwrap(), "mine one\ntwo\n");
    bench.presses("cmd-w");
    assert_eq!(bench.front(), None);
    assert_eq!(bench.view(), CenterView::Session, "the chat is back");
}

#[gpui_kit::test]
fn one_key_goes_to_the_code_and_back(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    bench.presses("cmd-e");
    assert_eq!(bench.view(), CenterView::Code);
    assert!(bench.sees(ids::CODE_NOTHING), "no file is open yet");
    bench.presses("cmd-e");
    assert_eq!(bench.view(), CenterView::Session);
    let path = bench.file("total.dart", "one\ntwo\n");
    bench.opens(&path);
    bench.presses("cmd-e");
    bench.presses("cmd-e");
    assert!(!bench.sees(ids::CODE_NOTHING));
    bench.cx.simulate_input("mine ");
    frame(bench.cx);
    let text = bench.page.read_with(bench.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap();
        field.read(cx).text().to_string()
    });
    assert_eq!(text, "mine one\ntwo\n", "the keyboard is in the text again");
}

#[gpui_kit::test]
fn tabs_are_walked_and_a_preview_gives_way(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let files = ["one.rs", "two.rs", "three.rs"].map(|name| bench.file(name, "a\n"));
    for file in &files {
        bench.opens(file);
    }
    bench.presses("cmd-shift-]");
    assert_eq!(bench.front().as_ref(), Some(&files[0]));
    bench.presses("cmd-shift-[");
    assert_eq!(bench.front().as_ref(), Some(&files[2]));
    let looks = ["four.rs", "five.rs"].map(|name| bench.file(name, "a\n"));
    for look in &looks {
        bench.cx.update(|window, cx| {
            bench
                .page
                .update(cx, |page, cx| page.open(look, How::Preview, window, cx));
        });
        frame(bench.cx);
    }
    let count = bench
        .page
        .read_with(bench.cx, |page, _| page.desk().tabs().len());
    assert_eq!(count, 4, "the second look took the place of the first");
}

#[gpui_kit::test]
fn a_file_that_is_not_there_and_one_that_is_only_read_say_so(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let nowhere = bench.room.path().join("nowhere.rs");
    bench.opens(&nowhere);
    assert!(!bench.sees(ids::CODE_REASON));
    let path = bench.file("windows.txt", "");
    fs::write(
        &path,
        b"\xcf\xf0\xe8\xe2\xe5\xf2, \xec\xe8\xf0\n".repeat(20),
    )
    .unwrap();
    bench.opens(&path);
    assert!(bench.sees(ids::CODE_REASON), "it is not UTF-8");
    bench.cx.simulate_input("mine");
    frame(bench.cx);
    let is_edited = bench.page.read_with(bench.cx, |page, cx| {
        page.front().unwrap().read(cx).is_edited()
    });
    assert!(!is_edited, "a file that is only read takes no letters");
}
