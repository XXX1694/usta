use std::fs;
use std::time::Duration;

use ade_ui::editor::document::Document;
use ade_ui::editor::reasons::Reason;
use gpui_kit::component::input::RopeExt as _;
use gpui_kit::{Entity, Pixels, TestAppContext, px};

use crate::editor_file::{Desk, FIRST};
use crate::editor_page::{Bench, bench};
use crate::support::{frame, wait_until};

const TEN_SECONDS: Duration = Duration::from_secs(11);

impl Desk<'_> {
    pub fn looks(&mut self, document: &Entity<Document>) {
        self.cx.update(|window, cx| {
            document.update(cx, |document, cx| document.looks(window, cx));
        });
    }

    pub fn undoes(&mut self, document: &Entity<Document>) {
        self.cx.update(|window, cx| {
            let field = document.read(cx).field().unwrap().clone();
            field.update(cx, |field, cx| field.focus(window, cx));
        });
        frame(self.cx);
        self.cx.simulate_keystrokes("cmd-z");
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn an_edit_of_the_agent_comes_into_the_text_by_itself(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    let his = FIRST.replace("two", "his\ntwo").replace("five", "FIVE");
    fs::write(&path, &his).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    assert_eq!(desk.text(&document), his);
    assert!(!desk.is_edited(&document) && desk.reasons(&document).is_empty());
    let lit = |desk: &Desk<'_>| {
        document.read_with(desk.cx, |document, _| {
            document.lit().map(|lit| lit.places.len())
        })
    };
    assert_eq!(lit(&desk), Some(2), "both places are shown");
    desk.passes(Duration::from_secs(2));
    assert_eq!(lit(&desk), None);
    desk.undoes(&document);
    assert_eq!(desk.text(&document), FIRST, "one step takes all of it back");
    assert!(desk.is_edited(&document));
}

#[gpui_kit::test]
fn an_edit_beside_mine_is_joined_told_and_can_be_taken_back(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "five", "mine\n");
    frame(desk.cx);
    fs::write(&path, FIRST.replace("one", "his\none")).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    let both = "his\none\ntwo\nthree\nfour\nmine\nfive\n";
    assert_eq!(desk.text(&document), both);
    assert!(desk.is_edited(&document));
    assert_eq!(desk.reasons(&document), [Reason::Joined(1)]);
    desk.types(&document, "three", "later\n");
    frame(desk.cx);
    desk.cx.update(|window, cx| {
        document.update(cx, |document, cx| {
            document.takes_back_what_was_joined(window, cx);
        });
    });
    frame(desk.cx);
    let without = "one\ntwo\nlater\nthree\nfour\nmine\nfive\n";
    assert_eq!(desk.text(&document), without);
    assert!(desk.reasons(&document).is_empty());
}

#[gpui_kit::test]
fn what_was_joined_is_told_for_ten_seconds(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "five", "mine\n");
    fs::write(&path, FIRST.replace("one", "his\none")).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    assert_eq!(desk.reasons(&document), [Reason::Joined(1)]);
    desk.passes(TEN_SECONDS);
    assert!(desk.reasons(&document).is_empty());
    assert!(desk.is_edited(&document));
}

#[gpui_kit::test]
fn letters_typed_while_the_agent_writes_are_all_there(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    for round in 0..5 {
        let now = fs::read_to_string(&path).unwrap();
        fs::write(&path, format!("his {round}\n{now}")).unwrap();
        desk.looks(&document);
        desk.types(&document, "five", &format!("mine {round}\n"));
        desk.looks(&document);
        frame(desk.cx);
    }
    let text = desk.text(&document);
    for round in 0..5 {
        for line in [format!("his {round}\n"), format!("mine {round}\n")] {
            assert_eq!(text.matches(&line).count(), 1, "{line:?} in {text:?}");
        }
    }
    desk.saves(&document);
    frame(desk.cx);
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
}

#[gpui_kit::test]
fn a_clash_leaves_the_text_of_the_person_alone(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    desk.types(&document, "two", "mine ");
    frame(desk.cx);
    fs::write(&path, FIRST.replace("two", "his two")).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    assert_eq!(desk.text(&document), FIRST.replace("two", "mine two"));
    let clash = Reason::Clash { at: 0, places: 1 };
    assert_eq!(desk.reasons(&document), [clash]);
}

#[gpui_kit::test]
fn a_file_that_went_and_came_back_is_no_trouble(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let path = desk.file("total.txt", FIRST);
    let document = desk.open("total.txt");
    fs::remove_file(&path).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    assert_eq!(desk.reasons(&document), [Reason::Gone]);
    assert_eq!(desk.text(&document), FIRST);
    fs::write(&path, FIRST.replace("one", "ONE")).unwrap();
    desk.looks(&document);
    frame(desk.cx);
    assert!(desk.reasons(&document).is_empty());
    assert_eq!(desk.text(&document), FIRST.replace("one", "ONE"));
}

fn top_of_the_cursor(bench: &mut Bench<'_>) -> Option<Pixels> {
    frame(bench.cx);
    bench.page.read_with(bench.cx, |page, cx| {
        let field = page.front()?.read(cx).field()?.read(cx);
        let row = field.text().offset_to_point(field.cursor()).row;
        Some(field.row_bounds(row)?.top())
    })
}

#[gpui_kit::test]
fn the_line_of_the_cursor_stays_where_it_was(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    bench.cx.executor().allow_parking();
    let lines = |from: usize, to: usize| -> String {
        (from..to).map(|line| format!("line {line}\n")).collect()
    };
    let path = bench.file("long.txt", &lines(0, 400));
    bench.opens(&path);
    let middle = lines(0, 200).len();
    bench.page.update(bench.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap().clone();
        field.update(cx, |field, cx| field.set_selected_range(middle..middle, cx));
    });
    let before = top_of_the_cursor(&mut bench).expect("the cursor is in view");
    fs::write(&path, format!("his\nhis\nhis\n{}", lines(0, 400))).unwrap();
    wait_until(bench.cx, "the file to be looked at", |cx| {
        bench.page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).text().to_string().starts_with("his\n")
        })
    });
    let after = top_of_the_cursor(&mut bench).expect("the cursor is in view");
    let moved = (after - before).abs();
    assert!(moved <= px(1.), "{before:?} became {after:?}");
}

#[gpui_kit::test]
fn a_large_file_is_never_written_twice_into_itself(cx: &mut TestAppContext) {
    let mut desk = Desk::new(cx);
    let text: String = (0..300_000).map(|at| format!("line {at}\n")).collect();
    let path = desk.file("large.txt", &text);
    let document = desk.open("large.txt");
    fs::write(&path, text.replacen("line 7\n", "his 7\n", 1)).unwrap();
    desk.looks(&document);
    desk.types(&document, "line 299000\n", "mine\n");
    frame(desk.cx);
    for _ in 0..5 {
        desk.passes(Duration::from_millis(250));
    }
    let now = desk.text(&document);
    assert_eq!(now.matches("line 100\n").count(), 1, "{} bytes", now.len());
    assert!(now.contains("mine\n"));
    let is_brought = now.contains("his 7\n");
    let waits = document.read_with(desk.cx, |document, _| document.waits_for_a_choice());
    assert!(is_brought || waits, "his edit is there or is asked about");
}
