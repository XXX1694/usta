use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use ade_ui::cockpit::FileMoved;
use ade_ui::editor::desk::How;
use ade_ui::editor::memory::Memory;
use ade_ui::editor::page::{CodePage, Side, renames};
use ade_ui::editor::reasons::Reason;
use gpui_kit::{AppContext as _, TestAppContext};

use crate::editor_page::{Bench, bench};
use crate::support::frame;

const A_SECOND: Duration = Duration::from_secs(1);

impl Bench<'_> {
    fn home(&self) -> PathBuf {
        self.room.path().join("data")
    }

    fn rests(&mut self) {
        self.cx.executor().advance_clock(A_SECOND);
        frame(self.cx);
    }

    fn starts_again(&mut self) {
        let (cockpit, home) = (self.cockpit.clone(), self.home());
        self.page = self.cx.update(|window, cx| {
            let page = cx.new(|cx| CodePage::new(cockpit, window, cx));
            page.update(cx, |page, cx| page.keeps_at(&home, window, cx));
            page
        });
        frame(self.cx);
        frame(self.cx);
    }

    fn tabs(&self) -> Vec<String> {
        self.page.read_with(self.cx, |page, _| {
            let front = page.desk().front();
            let tabs = page.desk().tabs().iter().map(|tab| {
                let name = tab.path.file_name().unwrap().to_string_lossy();
                match Some(tab.path.as_path()) == front {
                    true => format!("*{name}"),
                    false => name.into_owned(),
                }
            });
            tabs.collect()
        })
    }

    fn reasons_in_front(&self) -> Vec<Reason> {
        self.page.read_with(self.cx, |page, cx| {
            page.front()
                .map_or_else(Vec::new, |front| front.read(cx).reasons())
        })
    }

    fn wakes(&mut self) {
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.takes_the_keyboard(window, cx));
        });
        frame(self.cx);
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn the_same_files_are_open_after_a_restart(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let files = ["one.rs", "two.rs", "three.rs"].map(|name| bench.file(name, "a\n"));
    for file in &files {
        bench.opens(file);
    }
    bench.opens(&files[1]);
    bench.rests();
    bench.starts_again();
    assert_eq!(bench.tabs(), ["one.rs", "*two.rs", "three.rs"]);
    let read = |bench: &Bench<'_>| {
        bench
            .page
            .read_with(bench.cx, |page, _| page.document(&files[1]).is_some())
    };
    assert!(!read(&bench), "no file is read before it is looked at");
    bench.wakes();
    assert!(read(&bench));
    let others = bench
        .page
        .read_with(bench.cx, |page, _| page.document(&files[0]).is_some());
    assert!(!others);
}

#[gpui_kit::test]
fn two_files_side_by_side_stand_there_after_a_restart(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let files = ["one.rs", "two.rs"].map(|name| bench.file(name, "a\n"));
    for file in &files {
        bench.opens(file);
    }
    let sides = |bench: &Bench<'_>| {
        bench.page.read_with(bench.cx, |page, _| {
            let other = page.other_area().map(PathBuf::from);
            (page.side_in_front(), other)
        })
    };
    bench.cx.update(|window, cx| {
        bench.page.update(cx, |page, cx| {
            page.splits(window, cx);
            page.turns_to(Side::Right, window, cx);
        });
    });
    let before = sides(&bench);
    assert_eq!(before, (Some(Side::Right), Some(files[1].clone())));
    bench.rests();
    bench.starts_again();
    bench.wakes();
    assert_eq!(sides(&bench), before);
    assert_eq!(bench.tabs(), ["*one.rs", "two.rs"]);
}

#[gpui_kit::test]
fn after_a_fall_the_unsaved_text_is_there_and_says_why(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.txt", "one\n");
    bench.opens(&path);
    bench.cx.simulate_input("mine ");
    bench.rests();
    for (is_over, wanted) in [(false, Reason::Restored), (true, Reason::LeftUnsaved)] {
        if is_over {
            let memory = Memory::read(&bench.home()).unwrap();
            let memory = Memory { is_over, ..memory };
            memory.write(&bench.home()).unwrap();
        }
        bench.starts_again();
        bench.wakes();
        assert_eq!(bench.reasons_in_front(), [wanted], "ended well: {is_over}");
        let text = bench.page.read_with(bench.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).text().to_string()
        });
        assert_eq!(text, "mine one\n");
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "one\n");
}

#[gpui_kit::test]
fn a_file_written_by_half_is_offered_whole(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.txt", "new and ol");
    let writing = bench.home().join("kept").join("writing");
    fs::create_dir_all(&writing).unwrap();
    let copy = writing.join("999999-0-key.copy");
    fs::write(&copy, "old text\n").unwrap();
    let entry = serde_json::json!({
        "path": path,
        "is_private": false,
        "old": vec![0_u8; 32],
        "new": vec![1_u8; 32],
        "fresh": null,
        "copy": copy,
    });
    fs::write(writing.join("999999-0-key.json"), entry.to_string()).unwrap();
    bench.starts_again();
    assert_eq!(bench.tabs(), ["*total.txt"], "it is in front");
    bench.wakes();
    assert_eq!(bench.reasons_in_front(), [Reason::Torn]);
    bench.cx.update(|window, cx| {
        let front = bench.page.read(cx).front().unwrap().clone();
        front.update(cx, |document, cx| {
            document.puts_the_earlier_text_back(window, cx);
        });
    });
    frame(bench.cx);
    frame(bench.cx);
    assert!(bench.reasons_in_front().is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), "old text\n");
    let text = bench.page.read_with(bench.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap();
        field.read(cx).text().to_string()
    });
    assert_eq!(text, "old text\n");
}

#[gpui_kit::test]
fn a_closed_tab_does_not_come_back(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let files = ["one.rs", "two.rs"].map(|name| bench.file(name, "a\n"));
    bench.opens(&files[0]);
    bench.cx.update(|window, cx| {
        bench
            .page
            .update(cx, |page, cx| page.open(&files[1], How::ToStay, window, cx));
    });
    frame(bench.cx);
    bench.presses("cmd-w");
    bench.rests();
    bench.starts_again();
    assert_eq!(bench.tabs(), ["*one.rs"]);
}

#[gpui_kit::test]
fn an_unsaved_text_of_a_closed_tab_comes_back_after_a_restart(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let files = ["one.txt", "two.txt"].map(|name| bench.file(name, "a\n"));
    bench.opens(&files[0]);
    bench.opens(&files[1]);
    bench.cx.simulate_input("mine ");
    bench.rests();
    bench.presses("cmd-w");
    assert_eq!(bench.tabs(), ["*one.txt"]);
    bench.rests();
    bench.starts_again();
    assert_eq!(bench.tabs(), ["*one.txt", "two.txt"]);
}

#[gpui_kit::test]
fn a_tab_that_was_not_looked_at_goes_with_its_file(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.txt", "one\n");
    bench.opens(&path);
    bench.cx.simulate_input("mine ");
    bench.rests();
    bench.starts_again();
    let moved = path.with_file_name("sum.txt");
    let renamed = bench
        .cx
        .update(|_, cx| renames(path.clone(), moved.clone(), cx));
    let renamed = bench.cx.foreground_executor().block_test(renamed);
    assert!(renamed.is_ok());
    bench.cockpit.update(bench.cx, |_, cx| {
        cx.emit(FileMoved {
            from: path.clone(),
            to: moved.clone(),
        });
    });
    frame(bench.cx);
    assert_eq!(bench.tabs(), ["*sum.txt"]);
    bench.wakes();
    let text = bench.page.read_with(bench.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap();
        field.read(cx).text().to_string()
    });
    assert_eq!(text, "mine one\n");
}
