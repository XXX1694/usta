use std::fs;

use ade_ui::editor::desk::How;
use ade_ui::editor::spot::Spot;
use gpui_kit::TestAppContext;
use gpui_kit::component::input::RopeExt as _;

use crate::files_tree::{Yard, yard};
use crate::support::{frame, wait_until};

const CRATE: [&str; 1] = ["src/total.rs"];
const TOTAL: &str = "fn a() {\n    one();\n    two();\n    three();\n}\n\nfn b() {}\n";

impl Yard<'_> {
    fn reads_the_total(&mut self) {
        let path = self.path("src/total.rs");
        fs::write(&path, TOTAL).unwrap();
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
        });
        let page = self.page.clone();
        wait_until(self.cx, "what can be folded", |cx| {
            page.read_with(cx, |page, cx| {
                let field = page.front().and_then(|front| front.read(cx).field());
                field
                    .is_some_and(|field| !field.read(cx).display_map().fold_candidates().is_empty())
            })
        });
    }

    fn folded(&mut self) -> Vec<usize> {
        frame(self.cx);
        self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            let folded = field.read(cx).display_map().folded_ranges().iter();
            folded.map(|fold| fold.start_line).collect()
        })
    }

    fn row(&self) -> usize {
        self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            let field = field.read(cx);
            field.text().offset_to_point(field.cursor()).row
        })
    }

    fn paired(&mut self) -> Vec<usize> {
        frame(self.cx);
        self.page.read_with(self.cx, |page, cx| {
            page.front().unwrap().read(cx).paired(cx)
        })
    }
}

#[gpui_kit::test]
fn a_place_in_a_fold_is_opened_when_it_is_gone_to(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.reads_the_total();
    yard.presses("cmd-up down down cmd-alt-[");
    assert_eq!((yard.folded(), yard.row()), (vec![0], 0));
    yard.presses("cmd-alt-]");
    assert!(yard.folded().is_empty());

    yard.presses("cmd-alt-[");
    assert_eq!(yard.folded(), [0]);
    let front = yard
        .page
        .read_with(yard.cx, |page, _| page.front().cloned());
    front.unwrap().update(yard.cx, |document, cx| {
        document.goes_to_a_spot(Spot::line(3), cx);
    });
    assert!(yard.folded().is_empty(), "the line would stay hidden");
    assert_eq!(yard.row(), 2);
}

#[gpui_kit::test]
fn a_bracket_beside_the_cursor_shows_its_other_end(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.reads_the_total();
    let (open, close) = (TOTAL.find('{').unwrap(), TOTAL.find('}').unwrap());
    yard.presses("cmd-up end");
    assert_eq!(yard.paired(), [open, close]);
    yard.presses("home");
    assert!(yard.paired().is_empty());
}
