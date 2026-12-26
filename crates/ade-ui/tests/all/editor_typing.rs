use ade_ui::editor;
use gpui_kit::component::Root;
use gpui_kit::component::input::{Editor, EditorState};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div,
};

use crate::support::frame;

struct Page {
    field: Entity<EditorState>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Editor::new(&self.field))
    }
}

fn after_typing(
    path: &'static str,
    marked: &str,
    keys: &str,
    cx: &mut VisualTestContext,
) -> String {
    let at = marked.find('|').unwrap();
    let text = marked.replacen('|', "", 1);
    let field = cx.update(|window, cx| {
        let field = cx.new(|cx| editor::field(path, text, window, cx));
        let page = cx.new(|_| Page {
            field: field.clone(),
        });
        window.replace_root(cx, |window, cx| Root::new(page, window, cx));
        field
    });
    frame(cx);
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.set_selected_range(at..at, cx);
            field.focus(window, cx);
        });
    });
    frame(cx);
    match keys {
        "enter" => cx.simulate_keystrokes(keys),
        _ => cx.simulate_input(keys),
    }
    frame(cx);
    field.read_with(cx, |field, _| {
        let mut text = field.text().to_string();
        text.insert(field.cursor(), '|');
        text
    })
}

#[gpui_kit::test]
fn a_bracket_a_quote_and_enter_know_where_they_are_typed(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(editor::prepare);
    let cx = cx.add_empty_window();
    for (path, marked, keys, wanted) in [
        ("a.rs", "let a = |", "\"", "let a = \"|\""),
        ("a.rs", "let a = |", "(", "let a = (|)"),
        ("a.rs", "fn a<|>() {}", "'", "fn a<'|>() {}"),
        ("a.rs", "// see |", "(", "// see (|"),
        ("a.rs", "let a = \"see |\";", "(", "let a = \"see (|\";"),
        ("a.rs", "/*\nsee |\n*/", "(", "/*\nsee (|\n*/"),
        ("a.rs", "/*\n*/ see(|", "{", "/*\n*/ see({|}"),
        ("a.ts", "const a = |", "`", "const a = `|`"),
        (
            "a.ts",
            "const a = `\nsee |\n`",
            "(",
            "const a = `\nsee (|\n`",
        ),
        ("a.sql", "-- see |", "(", "-- see (|"),
        ("README.md", "it is |", "(", "it is (|"),
        ("a.dart", "void a() {|}", "enter", "void a() {\n  |\n}"),
        ("a.go", "func a() {|}", "enter", "func a() {\n\t|\n}"),
        ("a.py", "def a():|", "enter", "def a():\n    |"),
        ("a.py", "    # see a:|", "enter", "    # see a:\n    |"),
    ] {
        let found = after_typing(path, marked, keys, cx);
        assert_eq!(found, wanted, "{path}: {keys} in {marked:?}");
    }
}
