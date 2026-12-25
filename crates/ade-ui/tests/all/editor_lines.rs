use gpui_kit::TestAppContext;

use crate::editor_page::{Bench, bench};
use crate::support::frame;

const TEXT: &str = "fn one() {}\nfn two() {}\nfn three() {}\n";

impl Bench<'_> {
    pub fn text(&self) -> String {
        self.page.read_with(self.cx, |page, cx| {
            let front = page.front().unwrap().read(cx);
            front.field().unwrap().read(cx).text().to_string()
        })
    }

    pub fn chosen(&self) -> Vec<String> {
        self.page.read_with(self.cx, |page, cx| {
            let front = page.front().unwrap().read(cx);
            let field = front.field().unwrap().read(cx);
            let text = field.text().to_string();
            let chosen = field.selections().into_iter();
            chosen.map(|(place, _)| text[place].to_owned()).collect()
        })
    }
}

#[gpui_kit::test]
fn a_line_is_moved_doubled_remarked_and_removed_by_the_keys(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.rs", TEXT);
    bench.opens(&path);
    bench.presses("alt-down");
    assert_eq!(bench.text(), "fn two() {}\nfn one() {}\nfn three() {}\n");
    bench.presses("alt-up");
    assert_eq!(bench.text(), TEXT);
    bench.presses("cmd-/");
    assert_eq!(bench.text(), format!("// {TEXT}"));
    bench.presses("cmd-/");
    assert_eq!(bench.text(), TEXT);
    bench.presses("alt-shift-down");
    assert_eq!(bench.text(), format!("fn one() {{}}\n{TEXT}"));
    bench.presses("cmd-shift-k");
    assert_eq!(bench.text(), TEXT);
    bench.presses("cmd-z");
    assert_eq!(bench.text(), format!("fn one() {{}}\n{TEXT}"), "one step");
}

#[gpui_kit::test]
fn the_same_word_is_changed_in_three_places_at_once(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.rs", TEXT);
    bench.opens(&path);
    bench.presses("cmd-d");
    assert_eq!(bench.chosen(), ["fn"]);
    bench.presses("cmd-d");
    bench.presses("cmd-d");
    assert_eq!(bench.chosen(), ["fn"; 3]);
    bench.cx.simulate_input("pub fn");
    frame(bench.cx);
    assert_eq!(bench.text(), TEXT.replace("fn", "pub fn"));
    bench.presses("cmd-z");
    bench.presses("cmd-shift-l");
    assert_eq!(bench.chosen().len(), 3);
}
