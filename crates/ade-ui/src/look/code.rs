use gpui_kit::Hsla;
use gpui_kit::component::highlighter::HighlightThemeStyle;
use serde_json::{Map, Value, json};

use super::Look;
use super::kit::written;

const STRONG: u16 = 600;

pub(super) fn painted(look: &Look) -> Option<HighlightThemeStyle> {
    let Look {
        ground,
        line,
        ink,
        code,
        ..
    } = look;
    let mut parts = states(look);
    parts.insert("syntax".to_owned(), Value::Object(syntax(look)));
    let mut style: HighlightThemeStyle = serde_json::from_value(Value::Object(parts)).ok()?;
    style.editor_background = Some(ground.page);
    style.editor_foreground = Some(code.text);
    style.editor_active_line = Some(ground.inset);
    style.editor_line_number = Some(ink.off);
    style.editor_active_line_number = Some(ink.off);
    style.editor_invisible = Some(line.hair);
    Some(style)
}

fn states(look: &Look) -> Map<String, Value> {
    let (state, quiet) = (&look.state, look.ink.quiet);
    let roles = [
        ("error", state.failed),
        ("warning", quiet),
        ("info", quiet),
        ("hint", quiet),
        ("success", state.passed),
        ("created", state.passed),
        ("modified", quiet),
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
