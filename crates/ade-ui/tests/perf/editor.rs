use std::time::Duration;

use ade_ui::editor;
use gpui_kit::component::Root;
use gpui_kit::component::input::{Editor, EditorState, RopeExt as _};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div, relative,
};

use super::{Frames, memory};
use crate::support::frame;

const KEY_BUDGET: Duration = Duration::from_millis(8);
const KEYS: usize = 120;
const ITEM: &str = "pub fn total_of_trip(items: &[Item], rate: Money) -> Money {\n    let mut sum = Money::zero();\n    for item in items {\n        // the price is for one\n        sum += item.price * item.count;\n    }\n    let label = format!(\"sum {sum}\");\n    tracing::debug!(%label);\n    sum * rate\n}\n";

struct Page {
    field: Entity<EditorState>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let whole = Editor::new(&self.field).h(relative(1.));
        div().size_full().child(whole)
    }
}

fn opened(lines: usize, cx: &mut VisualTestContext) -> Entity<EditorState> {
    let text = ITEM.repeat(lines / ITEM.lines().count());
    let field = cx.update(|window, cx| {
        let field = cx.new(|cx| editor::field("src/total.rs", text, window, cx));
        let page = cx.new(|_| Page {
            field: field.clone(),
        });
        window.replace_root(cx, |window, cx| Root::new(page, window, cx));
        field
    });
    frame(cx);
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            let middle = field.text().line_start_offset(lines / 2);
            field.set_selected_range(middle..middle, cx);
            field.focus(window, cx);
        });
    });
    frame(cx);
    field
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_key_in_a_long_file_is_drawn_within_its_budget(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(editor::prepare);
    let cx = cx.add_empty_window();
    for lines in [10_000, 100_000] {
        let field = opened(lines, cx);
        memory("an_open_file");
        println!("PERF a file of {lines} lines");
        for (name, keys) in [
            ("editor_letters", ["l", "e", "t", "x"]),
            ("editor_enter", ["enter"; 4]),
            ("editor_brackets_and_quotes", ["(", "\"", "[", "{"]),
        ] {
            let before = field.read_with(cx, |field, _| field.text().len());
            let mut frames = Frames::new(name);
            for key in 0..KEYS {
                frames.frame(cx, |cx| match keys[key % keys.len()] {
                    "enter" => cx.simulate_keystrokes("enter"),
                    letter => cx.simulate_input(letter),
                });
            }
            let after = field.read_with(cx, |field, _| field.text().len());
            assert!(after >= before + KEYS, "{name}: the keys did not arrive");
            let took = frames.report();
            let is_measured = !cfg!(debug_assertions) && lines == 10_000;
            assert!(
                !is_measured || took < KEY_BUDGET,
                "{name}: 95% of keys must be drawn within {KEY_BUDGET:?}, took {took:?}"
            );
        }
    }
}
