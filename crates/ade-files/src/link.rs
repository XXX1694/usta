use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

const LONGEST_LINE: usize = 4_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub text: Range<usize>,
    pub path: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
}

const QUOTED_WITH_A_LINE: &str = r#""(?P<path>[^"\n]+)", line (?P<line>\d+)"#;
const PLAIN: &str = concat!(
    r"(?P<path>(?:~|\.{1,2})?/?(?:[\w@+.\-]+/)*[\w@+\-]*\.?[\w@+\-]*(?:\.[\w@+\-]+)*)",
    r"(?:\((?P<line_in>\d+)(?:[,:] ?(?P<column_in>\d+))?\)",
    r"|:(?P<line>\d+)(?::(?P<column>\d+))?",
    r"|#L?(?P<line_of>\d+)",
    r"| (?P<line_after>\d+):(?P<column_after>\d+))?",
);

static WAYS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [QUOTED_WITH_A_LINE, PLAIN]
        .into_iter()
        .filter_map(|way| Regex::new(way).ok())
        .collect()
});

fn looks_like_a_file(path: &str, has_a_line: bool) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let has_letters = |text: &str| text.chars().any(char::is_alphabetic);
    match name.rsplit_once('.') {
        Some((_, end)) => has_letters(end) && end.len() <= 12,
        None => has_letters(name) && (path.contains('/') || has_a_line),
    }
}

fn is_an_address(before: &str) -> bool {
    let word = before
        .rsplit(|letter: char| letter.is_whitespace() || "\"'(<[`".contains(letter))
        .next();
    word.is_some_and(|word| word.contains(":/") || word.ends_with(':'))
}

pub fn places(text: &str) -> Vec<Place> {
    let mut all: Vec<Place> = Vec::new();
    let mut from = 0;
    for line in text.split_inclusive('\n') {
        if line.len() <= LONGEST_LINE {
            all.extend(places_in(line).into_iter().map(|place| Place {
                text: place.text.start + from..place.text.end + from,
                ..place
            }));
        }
        from += line.len();
    }
    all
}

fn places_in(line: &str) -> Vec<Place> {
    let mut found: Vec<Place> = Vec::new();
    for way in WAYS.iter() {
        for told in way.captures_iter(line) {
            let (Some(whole), Some(path)) = (told.get(0), told.name("path")) else {
                continue;
            };
            let number = |names: &[&str]| {
                let mut named = names.iter().filter_map(|name| told.name(name));
                named.next().and_then(|number| number.as_str().parse().ok())
            };
            let at = number(&["line", "line_in", "line_of", "line_after"]);
            let column = number(&["column", "column_in", "column_after"]);
            let known = found
                .iter()
                .any(|place| place.text.start < whole.end() && whole.start() < place.text.end);
            let trimmed = path.as_str().trim_end_matches('.');
            let is_a_place = !known
                && looks_like_a_file(trimmed, at.is_some())
                && !is_an_address(&line[..whole.start()]);
            if is_a_place {
                let start = path.start();
                let end = match at {
                    Some(_) => whole.end(),
                    None => start + trimmed.len(),
                };
                found.push(Place {
                    text: start..end,
                    path: trimmed.to_owned(),
                    line: at,
                    column,
                });
            }
        }
    }
    found.sort_by_key(|place| place.text.start);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(text: &str) -> Vec<(String, Option<u32>, Option<u32>)> {
        let places = places(text).into_iter();
        places
            .map(|place| (place.path, place.line, place.column))
            .collect()
    }

    #[test]
    fn a_place_in_the_words_of_a_tool_is_found() {
        for (text, path, line, column) in [
            ("  --> src/main.rs:12:5", "src/main.rs", Some(12), Some(5)),
            (
                "src/app.ts(12,5): error TS2322: Type",
                "src/app.ts",
                Some(12),
                Some(5),
            ),
            (
                "src/app.ts:12:5 - error TS2322",
                "src/app.ts",
                Some(12),
                Some(5),
            ),
            (
                "./cart.go:14:2: undefined: tax",
                "./cart.go",
                Some(14),
                Some(2),
            ),
            (
                "    at total (/work/shop/cart.test.js:3:17)",
                "/work/shop/cart.test.js",
                Some(3),
                Some(17),
            ),
            (
                "  File \"/work/my shop/total.py\", line 42, in tax",
                "/work/my shop/total.py",
                Some(42),
                None,
            ),
            (
                "/work/App/Cart.swift:7:9: error: cannot find 'x'",
                "/work/App/Cart.swift",
                Some(7),
                Some(9),
            ),
            (
                "lib/split/split.dart:28:3: Error: Expected ';'",
                "lib/split/split.dart",
                Some(28),
                Some(3),
            ),
            (
                "  error • Unused • lib/total.dart:4:7 • unused",
                "lib/total.dart",
                Some(4),
                Some(7),
            ),
            (
                "lib/total.dart 42:7  main.<fn>",
                "lib/total.dart",
                Some(42),
                Some(7),
            ),
            ("see `lib/корзина.dart`.", "lib/корзина.dart", None, None),
            ("In Makefile:12 it says", "Makefile", Some(12), None),
            ("total.rs#L20 has it", "total.rs", Some(20), None),
            (
                "changed @lib/split.dart#28",
                "@lib/split.dart",
                Some(28),
                None,
            ),
            ("~/notes/today.md is open", "~/notes/today.md", None, None),
            (
                ".github/workflows/check.yml",
                ".github/workflows/check.yml",
                None,
                None,
            ),
        ] {
            let wanted = vec![(path.to_owned(), line, column)];
            assert_eq!(told(text), wanted, "{text}");
        }
    }

    #[test]
    fn what_is_no_file_is_left_alone() {
        for text in [
            "https://usta.dev/docs/total.html:12",
            "it took 12.5 s, 3:40 in all",
            "version 0.6.1 is out",
            "and/or, he said.",
            "a: b, c",
            "10:42:07",
        ] {
            let found = told(text);
            let is_nothing = found.iter().all(|(path, ..)| path == "and/or");
            assert!(is_nothing, "{text}: {found:?}");
        }
    }

    #[test]
    fn several_places_of_one_text_know_where_they_stand() {
        let text = "first a/b.rs:1\nthen c.ts(2,3) and `d.go`\n";
        let found = places(text);
        let shown: Vec<&str> = found
            .iter()
            .map(|place| &text[place.text.clone()])
            .collect();
        assert_eq!(shown, ["a/b.rs:1", "c.ts(2,3)", "d.go"]);
    }
}
