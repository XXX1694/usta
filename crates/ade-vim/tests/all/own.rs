use ade_vim::{Ask, Mode, News, Scroll};

use crate::desk::Desk;

#[test]
fn what_was_done_is_undone_and_done_again() {
    for (keys, wanted) in [
        ("dwu", "|one two three four\n"),
        ("dwdwuu", "|one two three four\n"),
        ("dwdw2u", "|one two three four\n"),
        ("dwdwuu<C-r>", "|two three four\n"),
        ("dwdwuu2<C-r>", "|three four\n"),
    ] {
        let mut desk = Desk::new("|one two three four\n");
        desk.presses(keys);
        assert_eq!(desk.shown(), wanted, "{keys}");
    }
}

#[test]
fn the_mode_and_what_is_typed_are_told() {
    let mut desk = Desk::new("|one two\nthree\n");
    for (key, mode, typed) in [
        ("d", Mode::Normal, "d"),
        ("2", Mode::Normal, "d2"),
        ("w", Mode::Normal, ""),
        ("v", Mode::Visual, ""),
        ("V", Mode::VisualLines, ""),
        ("<Esc>", Mode::Normal, ""),
        ("i", Mode::Insert, ""),
        ("<Esc>", Mode::Normal, ""),
        (":", Mode::Normal, ":"),
        ("w", Mode::Normal, ":w"),
        ("<BS>", Mode::Normal, ":"),
        ("<BS>", Mode::Normal, ""),
        ("/", Mode::Normal, "/"),
        ("t", Mode::Normal, "/t"),
        ("<Esc>", Mode::Normal, ""),
    ] {
        desk.presses(key);
        assert_eq!(
            (desk.vim.mode(), desk.vim.typed()),
            (mode, typed.to_owned()),
            "{key}"
        );
    }
}

#[test]
fn a_choice_is_shown_with_the_letter_under_the_cursor() {
    let mut desk = Desk::new("|one two\nthree\n");
    for (keys, wanted) in [
        ("v", Some(0..1)),
        ("e", Some(0..3)),
        ("w", Some(0..5)),
        ("o", Some(0..5)),
        ("V", Some(0..7)),
        ("j", Some(0..13)),
        ("<Esc>", None),
    ] {
        assert_eq!(desk.presses(keys).selection, wanted, "{keys}");
    }
}

#[test]
fn commands_after_a_colon_ask_the_window() {
    let replaced = News::Replaced {
        places: 2,
        lines: 2,
    };
    for (keys, wanted) in [
        (":w<CR>", vec![Ask::Save]),
        (":wa<CR>", vec![Ask::SaveAll]),
        (":q<CR>", vec![Ask::Close]),
        (":q!<CR>", vec![Ask::CloseAnyway]),
        (":wq<CR>", vec![Ask::SaveAndClose]),
        (":x<CR>", vec![Ask::SaveAndClose]),
        ("ZZ", vec![Ask::SaveAndClose]),
        ("ZQ", vec![Ask::CloseAnyway]),
        ("zz", vec![Ask::Scroll(Scroll::Middle)]),
        ("zt", vec![Ask::Scroll(Scroll::Top)]),
        ("zb", vec![Ask::Scroll(Scroll::Bottom)]),
        ("gd", vec![Ask::Definition]),
        ("<C-o><C-i>", vec![Ask::GoBack, Ask::GoAhead]),
        ("/o<CR>:noh<CR>", vec![]),
        (
            ":what<CR>",
            vec![Ask::Tell(News::NotACommand("what".to_owned()))],
        ),
        (
            "/none<CR>",
            vec![Ask::Tell(News::NotFound("none".to_owned()))],
        ),
        (
            "/\\(<CR>",
            vec![Ask::Tell(News::NotAPattern("\\(".to_owned()))],
        ),
        (":%s/o/0/<CR>", vec![Ask::Tell(replaced)]),
        (":w<Esc>", vec![]),
    ] {
        let mut desk = Desk::new("|one\ntwo\n");
        desk.presses(keys);
        assert_eq!(desk.asked, wanted, "{keys}");
    }
}

#[test]
fn the_clipboard_of_the_mac_is_two_registers() {
    let mut desk = Desk::new("|one two\n");
    desk.presses("\"+yw");
    assert_eq!(desk.clipboard.as_deref(), Some("one "));
    desk.clipboard = Some("his ".to_owned());
    desk.presses("\"+P");
    assert_eq!(desk.shown(), "his| one two\n");
    desk.clipboard = Some("line\n".to_owned());
    desk.presses("\"*p");
    assert_eq!(desk.shown(), "his one two\n|line\n");
}

#[test]
fn half_a_page_is_walked_at_once() {
    let text: String = (1..=50).map(|line| format!("{line}\n")).collect();
    let mut desk = Desk::new(&format!("|{text}"));
    let line = |desk: &Desk| desk.text[..desk.cursor].matches('\n').count() + 1;
    for (key, wanted) in [
        ("<C-d>", 11),
        ("<C-d>", 21),
        ("<C-u>", 11),
        ("<C-f>", 31),
        ("<C-b>", 11),
    ] {
        desk.presses(key);
        assert_eq!(line(&desk), wanted, "{key}");
    }
    desk.presses("d<C-d>");
    assert_eq!(desk.text.lines().count(), 39);
}

#[test]
fn a_click_ends_what_was_begun() {
    let mut desk = Desk::new("|one two\n");
    desk.presses("d");
    desk.vim.is_moved(4..4, 4);
    desk.cursor = 4;
    desk.presses("w");
    assert_eq!(desk.shown(), "one tw|o\n", "nothing was deleted");
    desk.vim.is_moved(0..3, 3);
    assert_eq!(desk.vim.mode(), Mode::Visual);
    desk.cursor = 3;
    desk.presses("d");
    assert_eq!(
        desk.shown(),
        "| two\n",
        "three letters, as they were chosen"
    );
    desk.vim.is_moved(1..3, 1);
    desk.cursor = 1;
    desk.presses("d");
    assert_eq!(desk.shown(), " |o\n", "and from the end to the start");
    desk.vim.is_moved(0..1, 1);
    desk.vim.is_moved(1..1, 1);
    assert_eq!(desk.vim.mode(), Mode::Normal);
}

#[test]
fn keys_nobody_knows_change_nothing() {
    for keys in [
        "dz",
        "Q",
        "gx",
        "d\"",
        "yiq",
        "cia",
        "zq",
        "\"",
        "\"ad<Esc>",
        "<Esc>",
        "&",
        "dfx",
        "ctx",
        "d5",
        "@",
    ] {
        let mut desk = Desk::new("on|e two\nthree\n");
        desk.presses(keys);
        desk.presses("<Esc>");
        assert_eq!(desk.text, "one two\nthree\n", "{keys}");
        assert_eq!(desk.vim.mode(), Mode::Normal, "{keys}");
    }
}

#[test]
fn any_row_of_keys_leaves_a_whole_text_and_a_cursor_inside() {
    let keys = "hjklwbe0$gGfxt;,%{}dcy><.pPxrooOinN/v V\"ai(\"'3 2J~u:*#";
    let letters: Vec<char> = keys.chars().collect();
    let mut dice = 7_u64;
    for round in 0..400 {
        let mut desk = Desk::new("|let a = f(x, \"б в\");\n\n  if a { b }\n\u{1f389}\n");
        let mut pressed = String::new();
        for _ in 0..60 {
            dice = dice
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let at = (dice >> 33) as usize % (letters.len() + 4);
            let key = letters.get(at).map_or("<Esc>".to_owned(), char::to_string);
            pressed.push_str(&key);
            desk.presses(&key);
            assert!(
                desk.text.is_char_boundary(desk.cursor),
                "{round}: {pressed}"
            );
        }
    }
}
