use std::ops::Range;

use ade_files::Span;
use gpui_kit::component::input::{Rope, RopeExt as _};

use super::lines;
use crate::syntax::Lang;

struct Line {
    start: usize,
    indent: usize,
    words: String,
}

fn lines_in(text: &Rope, rows: &Range<usize>) -> Vec<Line> {
    let line = |row: usize| {
        let whole = text.slice_line(row).to_string();
        let words = whole.trim_start();
        (!words.trim().is_empty()).then(|| Line {
            start: text.line_start_offset(row),
            indent: whole.len() - words.len(),
            words: words.trim_end().to_owned(),
        })
    };
    rows.clone().filter_map(line).collect()
}

fn with_a_mark(line: &Line, mark: &str) -> Option<Span> {
    let rest = line.words.strip_prefix(mark)?;
    let gap = usize::from(rest.starts_with(' '));
    let start = line.start + line.indent;
    Some(Span {
        old: start..start + mark.len() + gap,
        new: String::new(),
    })
}

fn by_the_line(lines: &[Line], mark: &str) -> Vec<Span> {
    let taken: Option<Vec<Span>> = lines.iter().map(|line| with_a_mark(line, mark)).collect();
    if let Some(taken) = taken {
        return taken;
    }
    let least = lines.iter().map(|line| line.indent).min().unwrap_or(0);
    let marks = lines.iter().map(|line| Span {
        old: line.start + least..line.start + least,
        new: format!("{mark} "),
    });
    marks.collect()
}

fn around(lines: &[Line], (open, close): (&str, &str)) -> Vec<Span> {
    let put = |at: usize, new: String| Span { old: at..at, new };
    let each = lines.iter().flat_map(|line| {
        let start = line.start + line.indent;
        let end = start + line.words.len();
        [
            put(start, format!("{open} ")),
            put(end, format!(" {close}")),
        ]
    });
    let bare = lines.iter().map(|line| {
        let rest = line.words.strip_prefix(open)?.strip_suffix(close)?;
        let start = line.start + line.indent;
        let ahead = open.len() + usize::from(rest.starts_with(' '));
        let behind = close.len() + usize::from(rest.len() > 1 && rest.ends_with(' '));
        let end = start + line.words.len();
        let cut = |old: Range<usize>| Span {
            old,
            new: String::new(),
        };
        Some([cut(start..start + ahead), cut(end - behind..end)])
    });
    let bare: Option<Vec<[Span; 2]>> = bare.collect();
    match bare {
        Some(bare) => bare.into_iter().flatten().collect(),
        None => each.collect(),
    }
}

pub fn remarked(text: &Rope, selections: &[Range<usize>], lang: Lang) -> Vec<Span> {
    let rows = lines::rows(text, selections);
    let lines: Vec<Line> = rows.iter().flat_map(|rows| lines_in(text, rows)).collect();
    if lines.is_empty() {
        return Vec::new();
    }
    match (lang.line_comment(), lang.block_comment()) {
        (Some(mark), _) => by_the_line(&lines, mark),
        (None, Some(marks)) => around(&lines, marks),
        (None, None) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use ade_files::Spans;

    use super::*;

    #[test]
    fn a_remark_is_put_and_taken_back() {
        for (lang, before, after) in [
            (
                Lang::Rust,
                "fn a() {\n    one();\n\n        two();\n}\n",
                "// fn a() {\n//     one();\n\n//         two();\n// }\n",
            ),
            (Lang::Python, "    a = 1\n    b\n", "    # a = 1\n    # b\n"),
            (Lang::Rust, "// a\nb\n", "// // a\n// b\n"),
            (
                Lang::Markup,
                "<p>\n  <b>\n",
                "<!-- <p> -->\n  <!-- <b> -->\n",
            ),
            (Lang::Css, "a {}\n", "/* a {} */\n"),
            (Lang::Json, "{}\n", "{}\n"),
        ] {
            let done = |text: &str| {
                let whole = Range {
                    start: 0,
                    end: text.len(),
                };
                let edits = remarked(&Rope::from(text), &[whole], lang);
                Spans::new(edits, text).unwrap().apply(text).unwrap()
            };
            assert_eq!(done(before), after, "{lang:?}");
            assert_eq!(done(&done(before)), before, "{lang:?} and back");
        }
        let tight = Rope::from("//a\n");
        let edits = remarked(&tight, &[Range::default()], Lang::Rust);
        assert_eq!(edits[0].old, 0..2, "a mark without a space");
    }
}
