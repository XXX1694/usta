use std::fs;

use ade_ui::editor::desk::How;
use ade_ui::editor::follow::Pace;
use ade_ui::editor::page::Side;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Modifiers, TestAppContext};

use crate::files_tree::{Yard, yard};
use crate::support::frame;

const SHOP: [&str; 4] = ["lib/a.dart", "lib/b.dart", "lib/c.dart", "README.md"];

fn name(path: Option<&std::path::Path>) -> Option<String> {
    let name = path?.file_name()?;
    Some(name.to_string_lossy().into_owned())
}

impl Yard<'_> {
    fn reads_both(&mut self, names: [&str; 2]) {
        for name in names {
            let path = self.path(name);
            fs::write(&path, "one\ntwo\nthree\n").unwrap();
            self.cx.update(|window, cx| {
                self.page
                    .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
            });
            frame(self.cx);
            frame(self.cx);
        }
    }

    fn areas(&mut self) -> (Option<String>, Option<String>, Option<Side>) {
        frame(self.cx);
        self.page.read_with(self.cx, |page, _| {
            let (front, other) = (page.path_in_front(), page.other_area());
            (name(front), name(other), page.side_in_front())
        })
    }

    fn has_a_sidebar(&self) -> bool {
        self.shell.read_with(self.cx, |shell, cx| {
            shell.cockpit().read(cx).sidebar_shown()
        })
    }
}

fn told(front: &str, other: &str, side: Side) -> (Option<String>, Option<String>, Option<Side>) {
    (Some(front.to_owned()), Some(other.to_owned()), Some(side))
}

#[gpui_kit::test]
fn two_files_stand_side_by_side_and_the_keyboard_goes_between(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.is_wide(1440.);
    let had_a_sidebar = yard.has_a_sidebar();
    yard.reads_both(["lib/a.dart", "lib/b.dart"]);
    yard.presses("cmd-\\");
    assert_eq!(yard.areas(), told("b.dart", "a.dart", Side::Left));
    yard.presses("cmd-alt-right");
    assert_eq!(yard.areas(), told("a.dart", "b.dart", Side::Right));
    yard.cx.simulate_input("mine ");
    let written = yard.page.read_with(yard.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap();
        field.read(cx).text().to_string()
    });
    assert!(written.contains("mine "), "{written}");

    let left = yard
        .cx
        .update(|window, _| window.find(ids::CODE_LEFT).bounds().center());
    yard.cx.simulate_click(left, Modifiers::none());
    assert_eq!(yard.areas(), told("b.dart", "a.dart", Side::Left));

    let had_two = yard.areas();
    yard.presses("cmd-e");
    assert_eq!(yard.has_a_sidebar(), had_a_sidebar, "the chat has it back");
    yard.presses("cmd-e");
    assert_eq!(yard.areas(), had_two);
    yard.presses("cmd-shift-\\");
    assert_eq!(yard.areas().1, None);
    assert_eq!(yard.has_a_sidebar(), had_a_sidebar);
}

#[gpui_kit::test]
fn a_closed_file_takes_its_area_with_it(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.is_wide(1440.);
    yard.reads_both(["lib/a.dart", "lib/b.dart"]);
    yard.presses("cmd-\\ cmd-w");
    assert_eq!(yard.areas(), (Some("a.dart".to_owned()), None, None));
}

#[gpui_kit::test]
fn the_agent_is_followed_in_the_other_area(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.is_wide(1440.);
    yard.reads_both(["lib/a.dart", "README.md"]);
    fs::write(yard.path("lib/b.dart"), "one\ntwo\nthree\n").unwrap();
    yard.presses("cmd-\\");
    yard.edits("lib/b.dart", 2);
    yard.presses("cmd-alt-f");
    assert_eq!(yard.areas(), told("README.md", "b.dart", Side::Left));
    yard.presses("down x");
    assert_eq!(yard.pace(), Some(Pace::Goes), "the person writes elsewhere");
    yard.presses("cmd-alt-right");
    assert_eq!(yard.areas(), told("b.dart", "README.md", Side::Right));
    assert_eq!(yard.pace(), Some(Pace::LetGo));
}

#[gpui_kit::test]
fn a_narrow_window_is_not_split(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.is_wide(880.);
    yard.reads_both(["lib/a.dart", "lib/b.dart"]);
    yard.presses("cmd-\\");
    assert_eq!(yard.areas(), (Some("b.dart".to_owned()), None, None));
}
