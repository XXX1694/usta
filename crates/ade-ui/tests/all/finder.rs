use std::fs;
use std::time::Duration;

use ade_ui::cockpit::CenterView;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::RopeExt as _;
use gpui_kit::test::TestWindowExt as _;

use crate::files_tree::{Yard, yard};
use crate::support::wakeups::live_for;
use crate::support::{frame, wait_until};

const SHOP: [&str; 5] = [
    "lib/split/split.dart",
    "lib/split/split_controller.dart",
    "lib/split/settle_up.dart",
    "lib/main.dart",
    "README.md",
];
const ANSWERED: Duration = Duration::from_millis(400);

impl Yard<'_> {
    fn seeks(&mut self, words: &str) {
        self.presses("cmd-p");
        self.says(words);
    }

    fn says(&mut self, words: &str) {
        self.types(words);
        live_for(ANSWERED, self.cx);
        frame(self.cx);
    }

    fn has_a_palette(&mut self) -> bool {
        self.cx.update(|window, cx| window.has_active_dialog(cx))
    }

    fn finds_nothing(&mut self) -> bool {
        self.cx
            .update(|window, _| window.try_find(ids::PALETTE_NOTHING).is_some())
    }

    fn writes(&self, name: &str, text: &str) {
        fs::write(self.path(name), text).unwrap();
    }

    fn front(&self) -> Option<String> {
        self.page.read_with(self.cx, |page, _| {
            let name = page.desk().front()?.file_name()?;
            Some(name.to_string_lossy().into_owned())
        })
    }

    fn chosen(&self) -> (usize, String) {
        self.page.read_with(self.cx, |page, cx| {
            let document = page.front().unwrap().read(cx);
            let field = document.field().unwrap().read(cx);
            let (place, _) = field.selections()[0].clone();
            let line = field.text().offset_to_point(place.start).row + 1;
            (line, field.text().to_string()[place].to_owned())
        })
    }

    pub fn view(&self) -> CenterView {
        self.shell
            .read_with(self.cx, |shell, cx| shell.cockpit().read(cx).view())
    }

    fn goes_to_the_chat(&mut self) {
        let cockpit = self
            .shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone());
        let session = self.session.id;
        cockpit.update(self.cx, |cockpit, cx| cockpit.open_session(session, cx));
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn a_few_letters_and_enter_open_a_file(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.seeks("splc");
    yard.presses("enter");
    assert_eq!(yard.view(), CenterView::Code);
    assert_eq!(
        yard.tabs(),
        [("split_controller.dart".to_owned(), false)],
        "to stay"
    );
    assert!(!yard.has_a_palette());
    yard.seeks("ызд");
    yard.presses("enter");
    assert_eq!(
        yard.front().as_deref(),
        Some("split.dart"),
        "the other layout"
    );
}

#[gpui_kit::test]
fn enter_waits_for_the_answer_to_the_last_letter(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.presses("cmd-p");
    yard.cx.simulate_input("settle");
    yard.cx.update(|window, cx| window.press("enter", cx));
    frame(yard.cx);
    frame(yard.cx);
    assert_eq!(yard.front().as_deref(), Some("settle_up.dart"));
    assert!(!yard.has_a_palette());
}

#[gpui_kit::test]
fn a_line_after_the_name_and_a_line_alone(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.writes("lib/main.dart", "one\ntwo\nthree\nfour");
    yard.seeks("main:3");
    yard.presses("enter");
    assert_eq!(yard.front().as_deref(), Some("main.dart"));
    assert_eq!(yard.chosen(), (3, String::new()));

    yard.presses("ctrl-g");
    yard.says("2");
    yard.presses("enter");
    assert_eq!(yard.chosen().0, 2);
    yard.seeks(":90");
    yard.presses("enter");
    assert_eq!(yard.chosen().0, 4, "there is no line 90: the last one");
    yard.cx.simulate_input("mine ");
    frame(yard.cx);
    let text = yard.page.read_with(yard.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap();
        field.read(cx).text().to_string()
    });
    assert_eq!(text, "one\ntwo\nthree\nmine four", "the keyboard is there");
}

#[gpui_kit::test]
fn the_text_of_the_project_is_searched_with_what_is_not_saved(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.writes("lib/split/split.dart", "class Split {}\n// the weights\n");
    yard.seeks("%the weights");
    yard.presses("enter");
    assert_eq!(yard.front().as_deref(), Some("split.dart"));
    assert_eq!(yard.chosen(), (2, "the weights".to_owned()));

    yard.cx.simulate_input("lighthouse");
    frame(yard.cx);
    yard.seeks("%lighthouse");
    assert!(!yard.finds_nothing());
    yard.presses("enter");
    assert_eq!(yard.chosen(), (2, "lighthouse".to_owned()));
    yard.seeks("%the weights");
    assert!(yard.finds_nothing(), "it stands only on the disk");
}

#[gpui_kit::test]
fn a_word_that_stands_only_in_the_text_is_shown_at_once(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.writes("README.md", "The harbour is empty.\n");
    yard.seeks("harbour");
    assert!(!yard.finds_nothing(), "the line is there");
    yard.presses("down enter");
    assert!(!yard.has_a_palette(), "one press goes to the line");
    assert_eq!(yard.front().as_deref(), Some("README.md"));
    assert_eq!(yard.chosen(), (1, "harbour".to_owned()));
    assert!(!yard.path("harbour").exists(), "nothing else is offered");
}

#[gpui_kit::test]
fn an_enter_before_the_answer_goes_to_the_line_and_makes_no_file(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.writes("README.md", "The harbour is empty.\n");
    yard.presses("cmd-p");
    yard.types("harbour");
    yard.presses("enter");
    wait_until(yard.cx, "the file with the word", |cx| {
        live_for(ANSWERED, cx);
        !cx.update(|window, cx| window.has_active_dialog(cx))
    });
    frame(yard.cx);
    assert_eq!(yard.front().as_deref(), Some("README.md"));

    yard.presses("cmd-p");
    yard.types("lighthouse");
    yard.presses("enter");
    live_for(ANSWERED, yard.cx);
    frame(yard.cx);
    assert!(yard.has_a_palette() && yard.finds_nothing());
    assert!(!yard.path("lighthouse.md").exists(), "nobody saw the offer");
}

#[gpui_kit::test]
fn a_name_that_is_nowhere_becomes_a_new_file(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.seeks("lib/basket.dart");
    assert!(yard.finds_nothing(), "neither a name nor a line is like it");
    yard.presses("enter");
    frame(yard.cx);
    assert!(yard.path("lib/basket.dart").is_file());
    assert_eq!(yard.front().as_deref(), Some("basket.dart"));
}

#[gpui_kit::test]
fn a_word_that_is_nowhere_makes_no_file_of_itself(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    let there = |yard: &Yard<'_>| fs::read_dir(yard.path("")).unwrap().count();
    let before = there(&yard);
    yard.seeks("lighthouse");
    for words in [None, Some("Mend the lighthouse.")] {
        if let Some(words) = words {
            yard.presses("cmd-a");
            yard.says(words);
        }
        assert!(yard.finds_nothing());
        yard.presses("enter");
        frame(yard.cx);
        assert!(yard.has_a_palette(), "Enter has nothing to take");
    }
    assert_eq!(there(&yard), before);
    assert_eq!(yard.front(), None);
}

#[gpui_kit::test]
fn the_files_that_were_open_stand_there_before_a_letter_is_typed(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    for name in ["main", "settle", "README"] {
        yard.seeks(name);
        yard.presses("enter");
    }
    yard.presses("cmd-p");
    yard.presses("enter");
    assert_eq!(
        yard.front().as_deref(),
        Some("settle_up.dart"),
        "the one before this one"
    );
    yard.goes_to_the_chat();
    yard.presses("cmd-p");
    yard.presses("enter");
    assert_eq!(yard.front().as_deref(), Some("settle_up.dart"));
    assert_eq!(yard.view(), CenterView::Code);
}

#[gpui_kit::test]
fn the_first_row_is_the_one_that_enter_takes_after_every_letter(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.presses("cmd-p");
    yard.presses("down down");
    yard.says("settle");
    yard.presses("enter");
    assert_eq!(yard.front().as_deref(), Some("settle_up.dart"));
}

#[gpui_kit::test]
fn an_enter_before_the_first_answer_is_not_lost(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.writes("README.md", "The harbour is empty.\n");
    yard.presses("cmd-p");
    yard.types("%harbour");
    yard.presses("enter");
    assert!(yard.has_a_palette(), "it waits for the answer");
    wait_until(yard.cx, "the file with the word", |cx| {
        live_for(ANSWERED, cx);
        !cx.update(|window, cx| window.has_active_dialog(cx))
    });
    frame(yard.cx);
    assert_eq!(yard.front().as_deref(), Some("README.md"));
}
