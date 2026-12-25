use std::fs;
use std::time::Duration;

use ade_ui::editor::hunt::{Row, Switch};
use ade_ui::editor::reasons::Reason;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;

use crate::files_tree::{Yard, yard};
use crate::support::{frame, wait_until};

const SHOP: [&str; 3] = ["lib/basket.dart", "lib/total.dart", "README.md"];
const BASKET: &str = "class Basket {\n  int weight = 0;\n  void add(int weight) {}\n}\n";
const TOTAL: &str = "int total(Basket it) => it.weight;\n";

impl Yard<'_> {
    fn has_the_shop(&mut self) {
        fs::write(self.path("lib/basket.dart"), BASKET).unwrap();
        fs::write(self.path("lib/total.dart"), TOTAL).unwrap();
        fs::write(self.path("README.md"), "Nothing here.\n").unwrap();
    }

    fn hunts(&mut self, words: &str) {
        self.presses("cmd-shift-f");
        frame(self.cx);
        self.cx.simulate_input(words);
        self.rests_the_hunt();
    }

    fn rests_the_hunt(&mut self) {
        self.cx.executor().advance_clock(Duration::from_millis(500));
        let page = self.page.clone();
        wait_until(self.cx, "the search to end", |cx| {
            cx.executor().advance_clock(Duration::from_millis(50));
            page.read_with(cx, |page, _| {
                page.hunt().is_some_and(|hunt| !hunt.is_running())
            })
        });
        frame(self.cx);
    }

    fn found(&self) -> Vec<(String, Vec<u32>)> {
        self.page.read_with(self.cx, |page, _| {
            let files = page.hunt().unwrap().model().files().iter();
            let mut found: Vec<(String, Vec<u32>)> = files
                .map(|file| {
                    let lines = file.hits.iter().map(|hit| hit.line).collect();
                    (file.path.clone(), lines)
                })
                .collect();
            found.sort();
            found
        })
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap()
    }

    fn is_hunting(&self) -> bool {
        self.page.read_with(self.cx, |page, _| page.is_hunting())
    }
}

#[gpui_kit::test]
fn a_word_is_found_in_the_project_and_enter_leads_to_it(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.has_the_shop();
    yard.hunts("weight");
    let found = [
        ("lib/basket.dart".to_owned(), vec![2, 3]),
        ("lib/total.dart".to_owned(), vec![1]),
    ];
    assert_eq!(yard.found(), found);
    yard.presses("enter");
    let row = yard.page.read_with(yard.cx, |page, _| {
        let model = page.hunt().unwrap().model();
        model.row(model.at().unwrap()).unwrap().0
    });
    assert!(matches!(row, Row::Line(0, 0)), "{row:?}");
    yard.presses("enter");
    frame(yard.cx);
    frame(yard.cx);
    assert!(!yard.is_hunting());
    let chosen = yard.page.read_with(yard.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap().read(cx);
        let chosen = field.selected_range();
        field.text().slice(chosen).to_string()
    });
    assert_eq!(chosen, "weight");
    yard.presses("cmd-shift-f");
    assert!(yard.is_hunting(), "the search is where it was left");
}

#[gpui_kit::test]
fn a_word_is_replaced_in_many_files_and_all_of_it_is_undone(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.has_the_shop();
    yard.hunts("weight");
    yard.presses("cmd-enter");
    frame(yard.cx);
    yard.cx.simulate_input("load");
    frame(yard.cx);
    assert_eq!(yard.read("lib/total.dart"), TOTAL, "it is only shown");
    yard.cx
        .update(|window, cx| window.click(ids::HUNT_SWAP, cx));
    let (basket, total) = (yard.path("lib/basket.dart"), yard.path("lib/total.dart"));
    wait_until(yard.cx, "the files to be written", |_| {
        fs::read_to_string(&basket).unwrap() == BASKET.replace("weight", "load")
            && fs::read_to_string(&total).unwrap() == TOTAL.replace("weight", "load")
    });
    let page = yard.page.clone();
    wait_until(yard.cx, "the count", |cx| {
        page.read_with(cx, |page, _| page.reason_of_the_swap().is_some())
    });
    let told = yard
        .page
        .read_with(yard.cx, |page, _| page.reason_of_the_swap());
    let swept = Reason::Swept {
        places: 3,
        files: 2,
    };
    assert_eq!(told, Some(swept));
    yard.rests_the_hunt();
    yard.cx
        .update(|window, cx| window.click(ids::code_act(0), cx));
    wait_until(yard.cx, "the files as they were", |_| {
        fs::read_to_string(&basket).unwrap() == BASKET
            && fs::read_to_string(&total).unwrap() == TOTAL
    });
}

#[gpui_kit::test]
fn what_is_left_out_stays_and_an_unsaved_text_is_not_written(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.has_the_shop();
    let basket = yard.path("lib/basket.dart");
    yard.cx.update(|window, cx| {
        yard.page.update(cx, |page, cx| {
            page.open(&basket, ade_ui::editor::desk::How::ToStay, window, cx);
        });
    });
    frame(yard.cx);
    frame(yard.cx);
    yard.cx.simulate_input("// mine\n");
    yard.hunts("weight");
    yard.presses("cmd-enter");
    frame(yard.cx);
    yard.cx.simulate_input("load");
    let first = yard.page.update(yard.cx, |page, cx| {
        let model = page.hunt().unwrap().model();
        let file = model
            .files()
            .iter()
            .position(|it| it.path.contains("total"));
        let row = Row::File(file.unwrap());
        cx.notify();
        model.rows().iter().position(|it| *it == row).unwrap()
    });
    frame(yard.cx);
    yard.cx
        .update(|window, cx| window.click(ids::hunt_tick(first), cx));
    frame(yard.cx);
    yard.presses("cmd-enter");
    let page = yard.page.clone();
    wait_until(yard.cx, "the text of the tab", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.document(&basket).unwrap().read(cx).field().unwrap();
            let text = field.read(cx).text().to_string();
            text == format!("// mine\n{BASKET}").replace("weight", "load")
        })
    });
    assert_eq!(
        yard.read("lib/basket.dart"),
        BASKET,
        "it was not saved before"
    );
    assert_eq!(yard.read("lib/total.dart"), TOTAL);
}

#[gpui_kit::test]
fn an_unfinished_expression_says_so_and_masks_narrow_the_search(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.has_the_shop();
    yard.hunts("weight");
    yard.page.update(yard.cx, |page, cx| {
        page.switches_the_hunt(Switch::Where, cx);
    });
    frame(yard.cx);
    yard.cx
        .update(|window, cx| window.click(ids::HUNT_ONLY, cx));
    yard.cx.simulate_input("**/total.*");
    yard.rests_the_hunt();
    assert_eq!(yard.found(), [("lib/total.dart".to_owned(), vec![1])]);
    yard.presses("cmd-shift-f");
    yard.page.update(yard.cx, |page, cx| {
        page.switches_the_hunt(Switch::Expression, cx);
    });
    yard.cx.simulate_input("wei(");
    yard.rests_the_hunt();
    assert!(yard.found().is_empty());
    yard.presses("cmd-w");
    assert!(
        yard.page
            .read_with(yard.cx, |page, _| page.hunt().is_none())
    );
}

#[gpui_kit::test]
fn an_open_file_without_edits_is_saved_after_a_replacement(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.has_the_shop();
    let total = yard.path("lib/total.dart");
    yard.cx.update(|window, cx| {
        yard.page.update(cx, |page, cx| {
            page.open(&total, ade_ui::editor::desk::How::ToStay, window, cx);
        });
    });
    frame(yard.cx);
    frame(yard.cx);
    yard.hunts("weight");
    yard.presses("cmd-enter");
    frame(yard.cx);
    yard.cx.simulate_input("load");
    yard.presses("cmd-enter");
    wait_until(yard.cx, "the file of the tab to be written", |_| {
        fs::read_to_string(&total).unwrap() == TOTAL.replace("weight", "load")
    });
    let page = yard.page.clone();
    wait_until(yard.cx, "the tab to be clean", |cx| {
        page.read_with(cx, |page, cx| {
            !page.document(&total).unwrap().read(cx).is_edited()
        })
    });
}
