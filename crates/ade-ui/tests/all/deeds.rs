use std::fs;
use std::time::{Duration, Instant};

use ade_ui::ids;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::files_tree::{Yard, yard};
use crate::support::keys::{bind, has_focus, press};
use crate::support::review::{FILE, desk};
use crate::support::wakeups::live_for;
use crate::support::{frame, open, wait_until};
use crate::tongues::CRATE;

const KEYS_IN_ZED: [usize; 15] = [2, 3, 5, 2, 3, 2, 1, 3, 3, 5, 2, 2, 4, 3, 1];
const SHOP: [&str; 3] = ["lib/basket.dart", "lib/total.dart", "README.md"];
const TEXT: &str = "one\ntwo\none\ntwo\none\nsix\n";
const SETTLES: Duration = Duration::from_millis(600);

struct Hand {
    deed: usize,
    keys: usize,
    began: Instant,
}

impl Hand {
    fn begins(deed: usize) -> Self {
        Self {
            deed,
            keys: 0,
            began: Instant::now(),
        }
    }

    fn presses(&mut self, keys: &str, yard: &mut Yard<'_>) {
        self.keys += keys.split(' ').count();
        yard.presses(keys);
    }

    fn presses_in_the_window(&mut self, keys: &str, cx: &mut VisualTestContext) {
        for key in keys.split(' ') {
            self.keys += 1;
            press(cx, key);
        }
    }

    fn ends(self, more_than_zed: usize) {
        let zed = KEYS_IN_ZED[self.deed - 1];
        let millis = self.began.elapsed().as_secs_f64() * 1_000.;
        println!(
            "DEED {} keys={} zed={zed} ms={millis:.1}",
            self.deed, self.keys
        );
        let most = zed + more_than_zed;
        assert!(self.keys <= most, "deed {}: {} keys", self.deed, self.keys);
    }
}

impl Yard<'_> {
    fn says_and_settles(&mut self, words: &str) {
        self.cx.simulate_input(words);
        live_for(SETTLES, self.cx);
        frame(self.cx);
    }

    fn is_at(&self, name: &str) -> bool {
        let path = self.path(name);
        self.page.read_with(self.cx, |page, _| {
            page.path_in_front() == Some(path.as_path())
        })
    }

    pub fn stands_in(&mut self, name: &str, text: &str) {
        self.reads(name);
        fs::write(self.path(name), text).unwrap();
        let front = self
            .page
            .read_with(self.cx, |page, _| page.front().cloned());
        front.unwrap().update_in(self.cx, |document, window, cx| {
            document.looks(window, cx);
        });
        let (page, text) = (self.page.clone(), text.to_owned());
        wait_until(self.cx, "the text", |cx| {
            page.read_with(cx, |page, cx| {
                let field = page.front().unwrap().read(cx).field().unwrap();
                *field.read(cx).text() == *text
            })
        });
        self.presses("cmd-up");
    }

    fn waits_for_a_list(&mut self) {
        wait_until(self.cx, "the list", |cx| {
            live_for(Duration::from_millis(50), cx);
            cx.update(|window, cx| window.has_active_dialog(cx))
        });
    }
}

#[gpui_kit::test]
fn deed_01_a_file_is_opened_by_a_piece_of_its_name(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    let mut hand = Hand::begins(1);
    hand.presses("cmd-p", &mut yard);
    yard.says_and_settles("tot");
    hand.presses("enter", &mut yard);
    assert!(yard.is_at("lib/total.dart"));
    hand.ends(0);
}

#[gpui_kit::test]
fn deeds_02_and_03_words_are_found_and_replaced_in_the_project(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    let (basket, total) = (yard.path("lib/basket.dart"), yard.path("lib/total.dart"));
    fs::write(&basket, "weight\n").unwrap();
    fs::write(&total, "a weight\n").unwrap();
    let mut hand = Hand::begins(2);
    hand.presses("cmd-shift-f", &mut yard);
    yard.says_and_settles("weight");
    hand.presses("enter enter", &mut yard);
    assert!(yard.is_at("lib/basket.dart"));
    hand.ends(0);

    let mut hand = Hand::begins(3);
    hand.presses("cmd-shift-f", &mut yard);
    hand.presses("cmd-enter", &mut yard);
    yard.says_and_settles("load");
    hand.presses("enter", &mut yard);
    wait_until(yard.cx, "both files", |_| {
        fs::read_to_string(&basket).unwrap() == "load\n"
            && fs::read_to_string(&total).unwrap() == "a load\n"
    });
    hand.ends(0);
}

#[gpui_kit::test]
fn deeds_04_and_05_a_name_leads_to_its_place_and_to_every_use(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn total() {}\nfn rate() { total() }\nfn sum() { total() }\n");
    yard.presses("cmd-down up home right right right right right right right right right right right right right");
    let from = yard.cursor();
    let mut hand = Hand::begins(4);
    hand.presses("f12", &mut yard);
    let page = yard.page.clone();
    wait_until(yard.cx, "the first line", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).cursor() < "fn total".len() + 1
        })
    });
    hand.presses("ctrl--", &mut yard);
    assert_eq!(yard.cursor().0, from.0);
    hand.ends(0);

    let mut hand = Hand::begins(5);
    hand.presses("shift-f12", &mut yard);
    yard.waits_for_a_list();
    hand.presses("down enter", &mut yard);
    frame(yard.cx);
    let second = "fn total() {}\nfn rate() { ".len();
    assert_eq!(yard.cursor().0, second);
    hand.ends(0);
}

#[gpui_kit::test]
fn deed_06_a_name_is_changed_in_two_files_after_a_look_at_them(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["Cargo.toml", "src/total.rs", "src/other.rs"]);
    let other = yard.path("src/other.rs");
    fs::write(&other, "total();\n").unwrap();
    let address = ade_lsp::uri::of(&other);
    fs::write(yard.room.path().join("other"), address).unwrap();
    yard.has_a_ready_server("fn total() {}\n");
    yard.presses("cmd-up right right right");
    let mut hand = Hand::begins(6);
    hand.presses("f2", &mut yard);
    frame(yard.cx);
    yard.cx.simulate_input("sum");
    hand.presses("enter", &mut yard);
    let page = yard.page.clone();
    wait_until(yard.cx, "the files", |cx| {
        page.read_with(cx, |page, _| {
            page.renaming().is_some_and(|it| it.sweeps().len() == 2)
        })
    });
    hand.presses("enter", &mut yard);
    wait_until(yard.cx, "the other file", |_| {
        fs::read_to_string(&other).unwrap() == "sum();\n"
    });
    let the_list_is_shown_first = 1;
    hand.ends(the_list_is_shown_first);
}

#[gpui_kit::test]
fn deeds_07_and_11_a_word_brings_its_import_and_a_symbol_is_found(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn a() {}\nfn total() {}\n\n");
    yard.presses("cmd-down");
    let mut hand = Hand::begins(7);
    yard.cx.simulate_input("HashM");
    yard.cx.executor().advance_clock(Duration::from_millis(150));
    let page = yard.page.clone();
    wait_until(yard.cx, "the offers", |cx| {
        page.read_with(cx, |page, _| {
            let offering = page.offering();
            offering.is_some_and(|offering| offering.labels() == ["HashMap"])
        })
    });
    frame(yard.cx);
    hand.presses("enter", &mut yard);
    wait_until(yard.cx, "the import", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).text().to_string().starts_with("use map;")
        })
    });
    hand.ends(0);

    let mut hand = Hand::begins(11);
    hand.presses("cmd-shift-o", &mut yard);
    yard.waits_for_a_list();
    yard.says_and_settles("tot");
    hand.presses("enter", &mut yard);
    frame(yard.cx);
    let place = yard.text().find("total").unwrap();
    assert_eq!(yard.cursor().0, place);
    hand.ends(0);
}

#[gpui_kit::test]
fn deed_08_a_mistake_is_mended_by_an_offered_deed(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn total() {}\nbad\n");
    yard.waits_for_one_mistake();
    yard.presses("cmd-up");
    let mut hand = Hand::begins(8);
    hand.presses("f8", &mut yard);
    hand.presses("cmd-.", &mut yard);
    let page = yard.page.clone();
    wait_until(yard.cx, "the menu of remedies", |cx| {
        page.read_with(cx, |page, _| page.mending().is_some())
    });
    hand.presses("enter", &mut yard);
    wait_until(yard.cx, "the line to be gone", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            *field.read(cx).text() == *"fn total() {}\n"
        })
    });
    hand.ends(0);
}

#[gpui_kit::test]
fn deeds_09_10_12_and_15_are_done_in_the_text(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_in("lib/total.dart", TEXT);
    let mut hand = Hand::begins(9);
    hand.presses("cmd-d cmd-d cmd-d", &mut yard);
    yard.cx.simulate_input("1");
    assert_eq!(yard.text(), TEXT.replace("one", "1"));
    hand.ends(0);

    yard.presses("cmd-z escape cmd-up");
    let mut hand = Hand::begins(10);
    hand.presses(
        "shift-down shift-down shift-down shift-down cmd-/",
        &mut yard,
    );
    assert!(yard.text().starts_with("// one\n// two\n// one\n// two\n"));
    hand.ends(0);

    let mut hand = Hand::begins(12);
    hand.presses("cmd-\\", &mut yard);
    hand.ends(0);

    yard.presses("cmd-shift-\\ cmd-up shift-down");
    let mut hand = Hand::begins(15);
    hand.presses("cmd-l", &mut yard);
    assert!(yard.shows_the_chat());
    hand.ends(0);
}

#[gpui_kit::test]
fn deeds_13_and_14_a_hunk_goes_back_and_the_rest_is_committed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    let mut hand = Hand::begins(13);
    hand.presses_in_the_window("cmd-shift-g down down down", cx);
    assert!(
        has_focus(cx, ids::DIFF_KEYS),
        "the arrow leads to the lines"
    );
    hand.presses_in_the_window("cmd-alt-z", cx);
    desk.wait_for(cx, "one hunk to be left", |view| {
        view.files.len() == 1 && view.files[0].hunks.len() == 1
    });
    assert!(desk.repo.read(FILE).starts_with("line 1\nline 2\n"));
    let the_list_stands_before_the_lines = 1;
    hand.ends(the_list_stands_before_the_lines);

    let mut hand = Hand::begins(14);
    hand.presses_in_the_window("cmd-shift-g", cx);
    cx.simulate_input("Say it better");
    hand.presses_in_the_window("enter", cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    let subject = desk.repo.git(&["log", "-1", "--format=%s"]);
    assert_eq!(subject.trim(), "Say it better");
    hand.ends(0);
}
