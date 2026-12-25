use std::ops::Range;
use std::time::Duration;

use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;

use crate::editor_page::{Bench, bench};
use crate::support::repo::{Repo, write};
use crate::support::{frame, wait_until};

const TEXT: &str = "one\ntwo\nthree\nfour\nfive\n";

impl Bench<'_> {
    fn changes(&self) -> Vec<(Range<usize>, Range<usize>)> {
        self.page.read_with(self.cx, |page, cx| {
            let front = page.front().unwrap().read(cx);
            let changes = front.git_changes().iter();
            changes
                .map(|change| (change.old.clone(), change.new.clone()))
                .collect()
        })
    }

    fn compares(&mut self) {
        self.cx.executor().advance_clock(Duration::from_millis(200));
        frame(self.cx);
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn changed_lines_are_marked_shown_and_put_back(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let repo = Repo::new();
    write(&repo.root, "total.txt", TEXT);
    repo.commit_all("Count the lines");
    let path = repo.root.join("total.txt");
    bench.opens(&path);
    wait_until(bench.cx, "the file to be read", |cx| {
        bench.page.read_with(cx, |page, cx| {
            page.front().unwrap().read(cx).field().is_some()
        })
    });
    bench.compares();
    assert!(bench.changes().is_empty());
    bench.presses("down");
    bench.cx.simulate_input("mine ");
    frame(bench.cx);
    bench.compares();
    assert_eq!(bench.changes(), [(1..2, 1..2)]);
    bench.presses("cmd-up");
    bench.cx.simulate_input("new\n");
    frame(bench.cx);
    bench.compares();
    assert_eq!(bench.changes(), [(0..0, 0..1), (1..2, 2..3)]);

    let mark = ids::code_change(&path, 1, 2);
    bench.cx.update(|window, cx| window.click(mark.clone(), cx));
    frame(bench.cx);
    frame(bench.cx);
    assert!(bench.sees(ids::CODE_CHANGE), "what it was stands below");
    bench
        .cx
        .update(|window, cx| window.click(ids::CODE_CHANGE_BACK, cx));
    frame(bench.cx);
    bench.compares();
    assert_eq!(bench.text(), format!("new\n{TEXT}"));
    assert_eq!(bench.changes(), [(0..0, 0..1)]);
    assert!(!bench.sees(ids::CODE_CHANGE));
}
