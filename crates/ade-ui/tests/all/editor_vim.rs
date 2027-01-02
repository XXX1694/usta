use std::fs;

use ade_ui::bar::cell::What;
use ade_ui::editor::desk::How;
use ade_ui::{ids, prefs, shortcuts};
use ade_vim::Mode;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, px, size};

use crate::files_tree::{Yard, yard};
use crate::support::{frame, wait_until};

const SHOP: [&str; 2] = ["lib/basket.dart", "lib/total.dart"];
const TEXT: &str = "one two three\nfour five\n";

impl Yard<'_> {
    fn has_vim(&mut self) {
        self.cx.update(|_, cx| {
            prefs::change(cx, |prefs| prefs.vim_keys = true);
        });
        frame(self.cx);
    }

    fn stands_with_vim(&mut self, text: &str) {
        self.stands_in("lib/total.dart", text);
        self.has_vim();
    }

    fn comes_to(&mut self, name: &str) {
        let path = self.path(name);
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
        });
        frame(self.cx);
        frame(self.cx);
    }

    fn commands(&mut self, letters: &str) {
        for letter in letters.chars() {
            let key = match letter {
                ' ' => "space".to_owned(),
                letter if letter.is_uppercase() => format!("shift-{}", letter.to_lowercase()),
                letter => letter.to_string(),
            };
            self.presses(&key);
        }
    }

    fn place_below(&mut self) -> Option<String> {
        let below = self.told_below();
        let place = below.into_iter().find(|(what, _)| *what == What::Place);
        place.map(|(_, words)| words)
    }

    fn is_told(&mut self, id: &'static str) -> bool {
        frame(self.cx);
        self.cx.update(|window, _| {
            let found = window.try_find(id);
            found.is_some_and(|found| found.visible())
        })
    }

    fn mode(&self) -> Option<Mode> {
        let mode = |page: &ade_ui::editor::page::CodePage| page.mode_of_vim().map(|it| it.0);
        self.page.read_with(self.cx, |page, _| mode(page))
    }

    fn stands_on(&self) -> std::ops::Range<usize> {
        self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).selected_range()
        })
    }
}

#[gpui_kit::test]
fn letters_are_letters_until_vim_is_chosen(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_in("lib/total.dart", TEXT);
    yard.types("dw");
    assert_eq!(yard.text(), format!("dw{TEXT}"));
    assert_eq!(yard.mode(), None);
}

#[gpui_kit::test]
fn commands_change_the_text_and_insert_writes_into_it(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_with_vim(TEXT);
    yard.commands("dw");
    assert_eq!(yard.text(), "two three\nfour five\n");
    assert_eq!(yard.mode(), Some(Mode::Normal));
    yard.commands("w");
    assert_eq!(yard.stands_on(), 4..4);
    yard.commands("cw");
    assert_eq!(yard.mode(), Some(Mode::Insert));
    yard.types("3 ");
    yard.presses("escape");
    assert_eq!(yard.text(), "two 3 \nfour five\n");
    yard.commands("j0.");
    assert_eq!(yard.text(), "two 3 \n3  five\n");
    yard.commands("ve");
    assert_eq!(yard.mode(), Some(Mode::Visual));
    assert_eq!(yard.stands_on(), 8..14);
    yard.commands("d");
    assert_eq!(yard.text(), "two 3 \n3\n");
}

#[gpui_kit::test]
fn what_vim_did_is_undone_by_one_letter(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_with_vim(TEXT);
    yard.commands("dd");
    assert_eq!(yard.text(), "four five\n");
    yard.commands("u");
    frame(yard.cx);
    assert_eq!(yard.text(), TEXT);
    assert_eq!(yard.mode(), Some(Mode::Normal));
    yard.presses("ctrl-r");
    frame(yard.cx);
    assert_eq!(yard.text(), "four five\n");
}

#[gpui_kit::test]
fn a_command_and_the_words_typed_after_it_are_undone_together(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_with_vim(TEXT);
    yard.commands("cw");
    yard.types("new");
    yard.presses("escape");
    yard.commands("wdw");
    assert_eq!(yard.text(), "new three\nfour five\n");
    yard.commands("u");
    frame(yard.cx);
    assert_eq!(yard.text(), "new two three\nfour five\n");
    yard.commands("u");
    frame(yard.cx);
    assert_eq!(yard.text(), TEXT);
    yard.commands("2");
    yard.presses("ctrl-r");
    frame(yard.cx);
    assert_eq!(yard.text(), "new three\nfour five\n");
    yard.commands("2u");
    frame(yard.cx);
    assert_eq!(yard.text(), TEXT);
}

#[gpui_kit::test]
fn commands_after_a_colon_save_and_close(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_with_vim(TEXT);
    let path = yard.path("lib/total.dart");
    yard.commands("dd");
    yard.presses(": w enter");
    wait_until(yard.cx, "the file to be written", |_| {
        fs::read_to_string(&path).unwrap() == "four five\n"
    });
    yard.presses(": % s / f / F / g enter");
    assert_eq!(yard.text(), "Four Five\n");
    yard.presses(": q ! enter");
    frame(yard.cx);
    let is_open = yard.page.read_with(yard.cx, |page, _| {
        page.path_in_front() == Some(path.as_path())
    });
    assert!(!is_open);
    assert_eq!(fs::read_to_string(&path).unwrap(), "four five\n");
}

#[gpui_kit::test]
fn the_shortcuts_of_the_mac_stay(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.cx.update(|_, cx| shortcuts::bind_keys(cx));
    yard.stands_with_vim(TEXT);
    let path = yard.path("lib/total.dart");
    yard.commands("dd");
    yard.presses("cmd-s");
    wait_until(yard.cx, "the file to be written", |_| {
        fs::read_to_string(&path).unwrap() == "four five\n"
    });
}

#[gpui_kit::test]
fn the_keys_of_the_window_with_option_and_shift_stay_too(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_with_vim(TEXT);
    yard.presses("shift-right shift-right");
    assert_eq!(yard.stands_on(), 0..2);
    yard.commands("d");
    assert_eq!(yard.text(), "e two three\nfour five\n");
    yard.presses("alt-down");
    assert_eq!(yard.text(), "four five\ne two three\n");
}

#[gpui_kit::test]
fn the_mode_is_read_in_the_bar_and_without_it_beside_the_path(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_in("lib/total.dart", TEXT);
    assert_eq!(yard.place_below().as_deref(), Some("1:1"));
    yard.has_vim();
    assert_eq!(yard.place_below().as_deref(), Some("Vim: normal1:1"));
    yard.commands("d");
    assert_eq!(yard.place_below().as_deref(), Some("d  Vim: normal1:1"));
    yard.commands("wi");
    assert_eq!(yard.place_below().as_deref(), Some("Vim: insert1:1"));
    assert!(!yard.is_told(ids::CODE_VIM));
    yard.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.status_bar = false);
    });
    assert!(yard.is_told(ids::CODE_VIM));
    yard.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.vim_keys = false);
    });
    assert!(!yard.is_told(ids::CODE_VIM));
    yard.types("dw");
    assert!(yard.text().starts_with("dw"));
}

#[gpui_kit::test]
fn vim_is_chosen_in_the_settings(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_in("lib/total.dart", TEXT);
    yard.cx.simulate_resize(size(px(1_440.), px(4_000.)));
    yard.presses("cmd-,");
    assert!(yard.is_told(ids::SETTINGS));
    yard.cx
        .update(|window, cx| window.click(ids::SETTINGS_VIM, cx));
    frame(yard.cx);
    assert_eq!(yard.mode(), Some(Mode::Normal));
}

#[gpui_kit::test]
fn a_click_between_two_words_begins_the_typing_anew(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_with_vim(TEXT);
    yard.commands("2i");
    yard.types("a");
    yard.presses("right");
    yard.types("b");
    yard.presses("escape");
    assert_eq!(
        yard.text(),
        "aobne two three\nfour five\n",
        "nothing is said twice"
    );
}

#[gpui_kit::test]
fn every_file_has_an_undo_of_its_own(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_in("lib/basket.dart", "basket\nof goods\n");
    yard.stands_with_vim(TEXT);
    yard.commands("cw");
    yard.types("new");
    yard.presses("escape");
    let total = yard.text();
    yard.comes_to("lib/basket.dart");
    yard.commands("dd");
    assert_eq!(yard.text(), "of goods\n");
    yard.comes_to("lib/total.dart");
    assert_eq!(yard.text(), total);
    yard.commands("u");
    frame(yard.cx);
    assert_eq!(yard.text(), TEXT, "the whole command, and only here");
    yard.comes_to("lib/basket.dart");
    yard.commands("u");
    frame(yard.cx);
    assert_eq!(yard.text(), "basket\nof goods\n");
}

#[gpui_kit::test]
fn what_the_agent_wrote_above_is_not_repeated_as_typed(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.stands_with_vim(TEXT);
    yard.commands("j0i");
    yard.types("ab ");
    fs::write(yard.path("lib/total.dart"), format!("// his line\n{TEXT}")).unwrap();
    let front = yard
        .page
        .read_with(yard.cx, |page, _| page.front().cloned());
    front.unwrap().update_in(yard.cx, |document, window, cx| {
        document.looks(window, cx);
    });
    let wanted = "// his line\none two three\nab four five\n";
    let page = yard.page.clone();
    wait_until(yard.cx, "his line", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            *field.read(cx).text() == *wanted
        })
    });
    yard.presses("escape");
    yard.commands(".");
    let twice = "// his line\none two three\nabab  four five\n";
    assert_eq!(yard.text(), twice);
}
