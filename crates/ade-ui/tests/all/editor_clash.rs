use std::fs;
use std::time::Duration;

use ade_files::Choice;
use ade_ui::editor::document::{Document, Kind};
use ade_ui::editor::reasons::Reason;
use ade_ui::editor::settle::Pick;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, TestAppContext};

use crate::editor_file::{Desk, FIRST};
use crate::editor_page::{Bench, bench};
use crate::support::{frame, wait_until};

const A_BREATH: Duration = Duration::from_millis(600);
const HIS: &str = "zero\none\nhis two\nthree\nfour\nhis five\n";
const MINE: &str = "one\nmine two\nthree\nfour\nmine five\n";

fn desk_in_dispute<'a>(cx: &'a mut TestAppContext) -> (Desk<'a>, Entity<Document>) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine ");
    desk.types(&document, "five", "mine ");
    frame(desk.cx);
    fs::write(&path, HIS).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    (desk, document)
}

impl Desk<'_> {
    fn picks(&mut self, document: &Entity<Document>, at: Option<usize>, choice: Choice) {
        self.cx.update(|window, cx| {
            document.update(cx, |document, cx| {
                let pick = match at {
                    Some(at) => Pick::One(document.site_place(at).unwrap(), choice),
                    None => Pick::All(choice),
                };
                document.picks(pick, window, cx);
            });
        });
        frame(self.cx);
    }

    fn places(&self, document: &Entity<Document>) -> Vec<(String, String)> {
        document.read_with(self.cx, |document, cx| {
            let text = document.field().unwrap().read(cx).text().to_string();
            let (_, sites) = document.sites().unwrap_or((Kind::Clash, &[]));
            let told = sites
                .iter()
                .map(|site| (text[site.place.clone()].to_owned(), site.other.to_string()));
            told.collect()
        })
    }
}

fn pair(mine: &str, his: &str) -> (String, String) {
    (mine.to_owned(), his.to_owned())
}

#[gpui_kit::test]
fn every_place_is_told_with_both_versions_and_nothing_is_written(cx: &mut TestAppContext) {
    let (mut desk, document) = desk_in_dispute(cx);
    assert_eq!(desk.text(&document), MINE, "nobody touched the text");
    let clash = Reason::Clash { at: 0, places: 2 };
    assert_eq!(desk.reasons(&document), [clash]);
    let both = [
        pair("mine two\n", "his two\n"),
        pair("mine five\n", "his five\n"),
    ];
    assert_eq!(desk.places(&document), both);
    desk.saves(&document);
    frame(desk.cx);
    assert_eq!(fs::read_to_string(desk.path("total.txt")).unwrap(), HIS);
    assert_eq!(desk.reasons(&document), [Reason::ChooseFirst(2)]);
}

#[gpui_kit::test]
fn the_last_choice_brings_the_rest_and_the_text_can_be_saved(cx: &mut TestAppContext) {
    let (mut desk, document) = desk_in_dispute(cx);
    desk.picks(&document, Some(0), Choice::Theirs);
    let half = "one\nhis two\nthree\nfour\nmine five\n";
    assert_eq!(desk.text(&document), half);
    assert_eq!(desk.places(&document), [pair("mine five\n", "his five\n")]);
    desk.picks(&document, Some(0), Choice::Both);
    let whole = "zero\none\nhis two\nthree\nfour\nmine five\nhis five\n";
    assert_eq!(desk.text(&document), whole);
    assert_eq!(desk.reasons(&document), [Reason::Settled]);
    desk.passes(Duration::from_secs(5));
    assert!(desk.reasons(&document).is_empty());
    desk.saves(&document);
    frame(desk.cx);
    assert_eq!(fs::read_to_string(desk.path("total.txt")).unwrap(), whole);
    assert!(!desk.is_edited(&document));
}

#[gpui_kit::test]
fn one_step_back_brings_the_text_and_the_dispute(cx: &mut TestAppContext) {
    let (mut desk, document) = desk_in_dispute(cx);
    desk.picks(&document, None, Choice::Theirs);
    assert_eq!(desk.text(&document), HIS);
    assert!(!desk.is_edited(&document));
    desk.undoes(&document);
    assert_eq!(desk.text(&document), MINE);
    assert_eq!(
        desk.places(&document).len(),
        2,
        "both places are asked again"
    );
    desk.picks(&document, None, Choice::Ours);
    assert_eq!(desk.text(&document), format!("zero\n{MINE}"));
    assert!(desk.is_edited(&document));
}

#[gpui_kit::test]
fn a_place_goes_with_the_text_and_knows_that_it_was_edited(cx: &mut TestAppContext) {
    let (mut desk, document) = desk_in_dispute(cx);
    desk.types(&document, "four", "above\n");
    frame(desk.cx);
    desk.types(&document, "two", "own ");
    frame(desk.cx);
    let both = [
        pair("mine own two\n", "his two\n"),
        pair("mine five\n", "his five\n"),
    ];
    assert_eq!(desk.places(&document), both);
    desk.passes(A_BREATH);
    assert_eq!(desk.places(&document), both, "met again after a pause");
    let touched = document.read_with(desk.cx, |document, _| {
        let (_, sites) = document.sites().unwrap();
        sites.iter().map(|site| site.is_touched).collect::<Vec<_>>()
    });
    assert_eq!(touched, [true, false]);
}

#[gpui_kit::test]
fn a_save_that_was_written_over_is_told_and_can_be_put_back(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine\n");
    desk.saves(&document);
    frame(desk.cx);
    fs::write(&path, FIRST.replace("five", "his\nfive")).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    let over = Reason::WrittenOver { at: 0, places: 1 };
    assert_eq!(desk.reasons(&document), [over]);
    let (kind, count) = document.read_with(desk.cx, |document, _| {
        let (kind, sites) = document.sites().unwrap();
        (kind, sites.len())
    });
    assert_eq!((kind, count), (Kind::WrittenOver, 1));
    desk.cx.update(|window, cx| {
        document.update(cx, |document, cx| document.puts_back(None, window, cx));
    });
    frame(desk.cx);
    let whole = "one\nmine\ntwo\nthree\nfour\nhis\nfive\n";
    assert_eq!(desk.text(&document), whole);
    assert!(desk.is_edited(&document) && desk.reasons(&document).is_empty());
}

#[gpui_kit::test]
fn a_save_over_what_the_agent_put_back_tells_which_lines_are_gone(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine\n");
    desk.saves(&document);
    frame(desk.cx);
    fs::write(&path, FIRST).unwrap();
    desk.types(&document, "five", "later\n");
    desk.saves(&document);
    frame(desk.cx);
    let over = Reason::WrittenOver { at: 0, places: 1 };
    assert!(desk.reasons(&document).contains(&over), "nobody else tells");
    desk.cx.update(|window, cx| {
        document.update(cx, |document, cx| document.puts_back(None, window, cx));
    });
    frame(desk.cx);
    desk.saves(&document);
    frame(desk.cx);
    let whole = "one\nmine\ntwo\nthree\nfour\nlater\nfive\n";
    assert_eq!(fs::read_to_string(&path).unwrap(), whole);
}

#[gpui_kit::test]
fn whoever_waits_for_a_save_hears_when_it_is_really_over(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    for (his, wanted) in [("zero\none", true), ("his one", false)] {
        desk.types(&document, "one", "mine\n");
        let now = fs::read_to_string(&path).unwrap();
        fs::write(&path, now.replacen("one", his, 1)).unwrap();
        if !wanted {
            desk.types(&document, "one", "my ");
        }
        let saved = desk
            .cx
            .update(|window, cx| document.update(cx, |document, cx| document.saves(window, cx)));
        let saved = desk.cx.foreground_executor().block_test(saved);
        assert_eq!(saved, wanted, "{his}");
        assert_eq!(desk.is_edited(&document), !wanted);
    }
}

#[gpui_kit::test]
fn lines_he_wrote_anew_are_told_quietly(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine ");
    desk.saves(&document);
    frame(desk.cx);
    fs::write(&path, FIRST.replace("two", "his own two")).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    assert_eq!(desk.reasons(&document), [Reason::Rewritten(1)]);
    assert!(desk.places(&document).is_empty(), "not before it is asked");
    document.update(desk.cx, |document, cx| {
        document.shows_what_was_rewritten(cx);
    });
    frame(desk.cx);
    let places = desk.places(&document);
    assert_eq!(places, [pair("his own two\n", "mine two\n")]);
}

fn bench_in_dispute<'a>(cx: &'a mut TestAppContext) -> Bench<'a> {
    let (_shell, mut bench) = bench(cx);
    bench.cx.executor().allow_parking();
    let path = bench.file("total.txt", FIRST);
    bench.opens(&path);
    bench.cx.simulate_input("mine ");
    frame(bench.cx);
    fs::write(&path, FIRST.replace("one", "his one")).unwrap();
    wait_until(bench.cx, "the dispute", |cx| {
        bench.page.read_with(cx, |page, cx| {
            page.front().unwrap().read(cx).waits_for_a_choice()
        })
    });
    bench.cx.executor().advance_clock(A_BREATH);
    frame(bench.cx);
    frame(bench.cx);
    bench
}

fn text_in(bench: &Bench<'_>) -> String {
    bench.page.read_with(bench.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap();
        field.read(cx).text().to_string()
    })
}

#[gpui_kit::test]
fn the_other_version_stands_under_mine_and_its_buttons_answer(cx: &mut TestAppContext) {
    let bench = bench_in_dispute(cx);
    let path = bench.front().unwrap();
    let part = |part: &str| ade_ui::ids::code_site(&format!("{}#0", path.display()), part);
    let (place, line) = bench.cx.update(|window, cx| {
        let place = window.find(part("place")).bounds();
        let field = bench.page.read(cx).front().unwrap().read(cx).field();
        let line = field.unwrap().read(cx).row_bounds(0).unwrap();
        (place, line)
    });
    assert_eq!(place.top(), line.bottom(), "right below my line");
    bench
        .cx
        .update(|window, cx| window.click(part("other"), cx));
    frame(bench.cx);
    frame(bench.cx);
    assert_eq!(text_in(&bench), FIRST.replace("one", "his one"));
    assert!(
        bench
            .cx
            .update(|window, _| window.try_find(part("place")).is_none())
    );
}

#[gpui_kit::test]
fn the_keyboard_answers_where_the_cursor_stands(cx: &mut TestAppContext) {
    let mut bench = bench_in_dispute(cx);
    bench.presses("alt-3");
    let both = FIRST.replace("one", "mine one\nhis one");
    assert_eq!(text_in(&bench), both);
    bench.presses("cmd-z");
    assert_eq!(text_in(&bench), FIRST.replace("one", "mine one"));
    bench.presses("f8");
    bench.presses("alt-1");
    bench.presses("cmd-s");
    let path = bench.front().unwrap();
    let written = fs::read_to_string(path).unwrap();
    assert_eq!(written, FIRST.replace("one", "mine one"));
}
