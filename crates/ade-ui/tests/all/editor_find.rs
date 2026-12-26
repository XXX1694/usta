use std::time::Duration;

use ade_ui::editor::find::Switch;
use ade_ui::ids;
use gpui_kit::TestAppContext;

use crate::editor_page::{Bench, bench};
use crate::support::frame;

const TEXT: &str = "total = 1\nTotal = 2\nsubtotal = 3\n\u{446}\u{435}\u{43d}\u{430} = 4\n";

impl Bench<'_> {
    fn seeks(&mut self, words: &str) {
        self.presses("cmd-f");
        self.cx.simulate_input(words);
        self.settles();
    }

    fn settles(&mut self) {
        for _ in 0..2 {
            self.cx.executor().advance_clock(Duration::from_millis(200));
            frame(self.cx);
        }
    }

    fn count(&self) -> (usize, usize) {
        self.page
            .read_with(self.cx, |page, _| page.finding().unwrap().count())
    }

    fn switches(&mut self, switch: Switch) {
        self.page
            .update(self.cx, |page, cx| page.switches(switch, cx));
        self.settles();
    }
}

#[gpui_kit::test]
fn a_word_is_found_walked_through_and_left_chosen(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.txt", TEXT);
    bench.opens(&path);
    bench.seeks("total");
    assert!(bench.sees(ids::FIND));
    assert_eq!(bench.count(), (1, 3));
    bench.presses("enter");
    assert_eq!(bench.count(), (2, 3));
    bench.presses("shift-enter");
    bench.presses("shift-enter");
    assert_eq!(bench.count(), (3, 3), "round the top");
    bench.presses("escape");
    assert!(!bench.sees(ids::FIND));
    assert_eq!(bench.chosen(), ["total"]);
    bench.cx.simulate_input("sum");
    frame(bench.cx);
    assert_eq!(bench.text(), TEXT.replace("subtotal", "subsum"));
}

#[gpui_kit::test]
fn the_case_whole_words_and_an_expression_narrow_it_down(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.txt", TEXT);
    bench.opens(&path);
    bench.seeks("total");
    bench.switches(Switch::Case);
    assert_eq!(bench.count().1, 2);
    bench.switches(Switch::Whole);
    assert_eq!(bench.count().1, 1);
    bench.switches(Switch::Expression);
    bench.seeks("(");
    let is_broken = |bench: &Bench<'_>| {
        bench
            .page
            .read_with(bench.cx, |page, _| page.finding().unwrap().is_broken())
    };
    assert!(is_broken(&bench) && bench.count() == (0, 0));
    bench.seeks("\\w+ = \\d");
    assert!(!is_broken(&bench));
    assert_eq!(bench.count().1, 4);
}

#[gpui_kit::test]
fn everything_is_replaced_in_one_step_and_the_count_follows_the_text(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.txt", TEXT);
    bench.opens(&path);
    bench.seeks("total");
    bench.cx.update(|window, cx| {
        bench.page.update(cx, |page, cx| {
            page.puts_instead_of_all(window, cx);
        });
    });
    bench.settles();
    let without = " = 1\n = 2\nsub = 3\n\u{446}\u{435}\u{43d}\u{430} = 4\n";
    assert_eq!(bench.text(), without);
    assert_eq!(bench.count(), (0, 0));
    bench.presses("escape");
    bench.presses("cmd-z");
    assert_eq!(bench.text(), TEXT, "one step back");
    bench.seeks("total");
    bench.presses("escape");
    bench.presses("cmd-f");
    bench.settles();
    assert_eq!(bench.count().1, 3, "the chosen word stands in the field");
}
