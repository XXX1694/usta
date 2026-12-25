use std::time::Duration;

use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;

use crate::files_tree::{Yard, yard};
use crate::support::{frame, wait_until};
use crate::tongues::CRATE;

impl Yard<'_> {
    fn labels(&self) -> Vec<String> {
        self.page.read_with(self.cx, |page, _| {
            let offering = page.offering();
            let labels = offering.map(|offering| offering.labels());
            let labels = labels.unwrap_or_default().into_iter();
            labels.map(str::to_owned).collect()
        })
    }

    fn types_and_waits_for(&mut self, typed: &str, wanted: &[&str]) {
        self.cx.simulate_input(typed);
        self.cx.executor().advance_clock(Duration::from_millis(150));
        let page = self.page.clone();
        wait_until(self.cx, "the offers", |cx| {
            page.read_with(cx, |page, _| {
                page.offering()
                    .is_some_and(|offering| offering.labels() == wanted)
            })
        });
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn a_word_is_offered_while_it_is_typed_and_brings_its_import(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn a() {}\n\n");
    yard.presses("cmd-down");
    yard.types_and_waits_for("ha", &["has_all", "HashMap", "HashSet"]);
    assert!(
        yard.cx
            .update(|window, _| window.try_find(ids::CODE_OFFERS).is_some())
    );
    yard.presses("down enter");
    assert!(yard.labels().is_empty());
    let page = yard.page.clone();
    wait_until(yard.cx, "the import", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).text().to_string().starts_with("use map;")
        })
    });
    assert_eq!(yard.text(), "use map;\nfn a() {}\n\nHashMap");
    assert_eq!(yard.cursor(), (27, 27), "it stays behind the word");
}

#[gpui_kit::test]
fn the_places_of_a_snippet_are_walked_by_tab(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn a() {}\n\n");
    yard.presses("cmd-down");
    yard.types_and_waits_for("has_", &["has_all"]);
    yard.presses("tab");
    assert_eq!(yard.text(), "fn a() {}\n\nhas_all(list, of)");
    assert_eq!(yard.cursor(), (19, 23));
    yard.cx.simulate_input("them");
    yard.presses("tab");
    assert_eq!(yard.cursor(), (25, 27));
    yard.presses("shift-tab");
    assert_eq!(yard.cursor(), (19, 23), "and back");
    yard.presses("tab tab");
    assert_eq!(yard.text(), "fn a() {}\n\nhas_all(them, of)");
    assert_eq!(yard.cursor(), (28, 28));
}

#[gpui_kit::test]
fn nothing_is_offered_in_a_comment_or_after_escape(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn a() {}\n\n");
    yard.presses("cmd-down");
    yard.types_and_waits_for("ha", &["has_all", "HashMap", "HashSet"]);
    yard.presses("escape");
    assert!(yard.labels().is_empty());
    yard.presses("enter");
    assert_eq!(yard.text(), "fn a() {}\n\nha\n", "a key does its own work");
    yard.cx.simulate_input("// ha");
    yard.cx.executor().advance_clock(Duration::from_millis(500));
    frame(yard.cx);
    assert!(yard.labels().is_empty());
}
