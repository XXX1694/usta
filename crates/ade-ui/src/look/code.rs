use gpui_kit::Hsla;
use gpui_kit::component::highlighter::HighlightThemeStyle;
use serde_json::{Map, Value, json};

use super::Look;
use super::kit::written;

const STRONG: u16 = 600;

pub(super) fn painted(look: &Look) -> Option<HighlightThemeStyle> {
    let mut style = page(look);
    style.insert("syntax".to_owned(), Value::Object(syntax(look)));
    serde_json::from_value(Value::Object(style)).ok()
}

fn page(look: &Look) -> Map<String, Value> {
    let Look {
        ground,
        line,
        ink,
        state,
        code,
        ..
    } = look;
    let roles = [
        ("editor.background", ground.page),
        ("editor.foreground", code.text),
        ("editor.active_line.background", ground.inset),
        ("editor.line_number", ink.off),
        ("editor.active_line_number", ink.off),
        ("editor.invisible", line.hair),
        ("error", state.failed),
        ("warning", ink.quiet),
        ("info", ink.quiet),
        ("hint", ink.quiet),
        ("success", state.passed),
        ("created", state.passed),
        ("modified", ink.quiet),
        ("deleted", state.failed),
    ];
    roles
        .into_iter()
        .map(|(name, color)| (name.to_owned(), Value::String(written(color).to_string())))
        .collect()
}

fn syntax(look: &Look) -> Map<String, Value> {
    let code = &look.code;
    let roles: [(Hsla, &[&str]); 10] = [
        (code.text, &["embedded", "primary", "variable"]),
        (code.keyword, &["keyword", "preproc", "variable.special"]),
        (
            code.string,
            &[
                "string",
                "string.escape",
                "string.regex",
                "string.special",
                "string.special.symbol",
                "text.code.span",
                "text.literal",
                "link_uri",
            ],
        ),
        (code.number, &["number", "boolean", "constant"]),
        (code.function, &["function", "link_text"]),
        (
            code.kind,
            &["type", "constructor", "enum", "variant", "label"],
        ),
        (code.property, &["property", "attribute"]),
        (code.tag, &["tag", "tag.doctype"]),
        (
            code.comment,
            &["comment", "comment_doc", "hint", "predictive"],
        ),
        (
            code.operator,
            &[
                "operator",
                "punctuation",
                "punctuation.bracket",
                "punctuation.delimiter",
                "punctuation.list_marker",
                "punctuation.special",
            ],
        ),
    ];
    let mut syntax = Map::new();
    for (color, names) in roles {
        for name in names {
            let style = json!({ "color": written(color).to_string() });
            syntax.insert((*name).to_owned(), style);
        }
    }
    let text = written(code.text).to_string();
    let strong = json!({ "color": &text, "font_weight": STRONG });
    let slanted = json!({ "color": &text, "font_style": "italic" });
    syntax.insert("title".to_owned(), strong.clone());
    syntax.insert("emphasis.strong".to_owned(), strong);
    syntax.insert("emphasis".to_owned(), slanted);
    syntax
}
