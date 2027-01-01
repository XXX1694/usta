use std::ops::Range;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::place::{Lines, Position, heard_range};
use crate::uri;

const MOST_MISTAKES: usize = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    Definition,
    References,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub path: PathBuf,
    pub place: Range<Position>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub words: String,
    pub place: Option<Range<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub of: Option<String>,
    pub kind: u64,
    pub depth: usize,
    pub target: Target,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weight {
    Error,
    Warning,
    Note,
    Hint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake {
    pub place: Range<usize>,
    pub weight: Weight,
    pub words: String,
    pub source: Option<String>,
    pub code: Option<String>,
}

impl Lead {
    pub(crate) fn ability(self) -> &'static str {
        match self {
            Lead::Definition => "definitionProvider",
            Lead::References => "referencesProvider",
        }
    }

    pub(crate) fn method(self) -> &'static str {
        match self {
            Lead::Definition => "textDocument/definition",
            Lead::References => "textDocument/references",
        }
    }
}

fn word(value: &Value, name: &str) -> Option<String> {
    Some(value.get(name)?.as_str()?.to_owned())
}

fn target(value: &Value) -> Option<Target> {
    let address = value.get("targetUri").or_else(|| value.get("uri"))?;
    let place = ["targetSelectionRange", "targetRange", "range"];
    let place = place.iter().find_map(|name| value.get(name))?;
    Some(Target {
        path: uri::path(address.as_str()?)?,
        place: heard_range(place)?,
    })
}

pub(crate) fn targets(answer: &Value) -> Vec<Target> {
    let all = match answer {
        Value::Array(all) => all.as_slice(),
        Value::Null => &[],
        one => std::slice::from_ref(one),
    };
    let mut targets: Vec<Target> = Vec::new();
    for target in all.iter().filter_map(target) {
        if !targets.contains(&target) {
            targets.push(target);
        }
    }
    targets
}

fn words_of(contents: &Value) -> Option<String> {
    match contents {
        Value::String(words) => Some(words.clone()),
        Value::Array(all) => {
            let all: Vec<String> = all.iter().filter_map(words_of).collect();
            Some(all.join("\n\n"))
        }
        Value::Object(_) => {
            let words = word(contents, "value")?;
            Some(match word(contents, "language") {
                Some(language) => format!("```{language}\n{words}\n```"),
                None => words,
            })
        }
        _ => None,
    }
}

pub(crate) fn told(answer: &Value, text: &str) -> Option<Told> {
    let words = words_of(answer.get("contents")?)?;
    let place = answer.get("range").and_then(heard_range);
    (!words.trim().is_empty()).then(|| Told {
        words,
        place: place.map(|place| Lines::of(text).range(&place)),
    })
}

fn symbols_in(all: &Value, path: &Path, depth: usize, of: Option<&str>, into: &mut Vec<Symbol>) {
    for one in all.as_array().into_iter().flatten() {
        let (Some(name), Some(kind)) = (word(one, "name"), one.get("kind")) else {
            continue;
        };
        let here = |name: &str| one.get(name).and_then(heard_range);
        let place = here("selectionRange").or_else(|| here("range"));
        let there = one.get("location").and_then(target);
        let target = there.or_else(|| {
            Some(Target {
                path: path.to_owned(),
                place: place?,
            })
        });
        let Some(target) = target else {
            continue;
        };
        into.push(Symbol {
            of: word(one, "containerName").or_else(|| of.map(str::to_owned)),
            kind: kind.as_u64().unwrap_or(0),
            depth,
            target,
            name: name.clone(),
        });
        if let Some(inside) = one.get("children") {
            symbols_in(inside, path, depth + 1, Some(&name), into);
        }
    }
}

pub(crate) fn symbols(answer: &Value, path: &Path) -> Vec<Symbol> {
    let mut symbols = Vec::new();
    symbols_in(answer, path, 0, None, &mut symbols);
    symbols
}

pub(crate) fn mistakes(told: &Value, text: &str) -> Vec<Mistake> {
    let lines = Lines::of(text);
    let mistake = |one: &Value| {
        let code = one.get("code").map(|code| match code {
            Value::String(code) => code.clone(),
            code => code.to_string(),
        });
        Some(Mistake {
            place: lines.range(&heard_range(one.get("range")?)?),
            weight: match one.get("severity").and_then(Value::as_u64) {
                Some(2) => Weight::Warning,
                Some(3) => Weight::Note,
                Some(4) => Weight::Hint,
                _ => Weight::Error,
            },
            words: word(one, "message")?,
            source: word(one, "source"),
            code,
        })
    };
    let all = told.as_array().into_iter().flatten();
    in_order(all.filter_map(mistake).take(MOST_MISTAKES).collect())
}

pub(crate) fn in_order(mut mistakes: Vec<Mistake>) -> Vec<Mistake> {
    mistakes.truncate(MOST_MISTAKES);
    mistakes.sort_by_key(|one| (one.place.start, one.place.end, one.weight));
    mistakes.dedup();
    mistakes
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn range(line: usize, from: usize, to: usize) -> Value {
        json!({
            "start": { "line": line, "character": from },
            "end": { "line": line, "character": to },
        })
    }

    #[test]
    fn a_place_is_told_in_three_ways_and_said_once() {
        let one = json!({ "uri": "file:///a.rs", "range": range(1, 2, 5) });
        let link = json!({
            "targetUri": "file:///a.rs",
            "targetRange": range(1, 0, 9),
            "targetSelectionRange": range(1, 2, 5),
        });
        let wanted = Target {
            path: "/a.rs".into(),
            place: Position { line: 1, wide: 2 }..Position { line: 1, wide: 5 },
        };
        for answer in [one.clone(), json!([one, one]), json!([link])] {
            assert_eq!(targets(&answer), std::slice::from_ref(&wanted), "{answer}");
        }
        assert!(targets(&Value::Null).is_empty());
        assert!(targets(&json!([{ "uri": "https://a", "range": range(0, 0, 0) }])).is_empty());
    }

    #[test]
    fn what_is_said_of_a_word_comes_in_many_forms() {
        let told = |contents: Value| {
            let answer = json!({ "contents": contents, "range": range(0, 0, 2) });
            super::told(&answer, "ab c").map(|told| (told.words, told.place))
        };
        let place = Some(0..2);
        assert_eq!(told(json!("a")), Some(("a".to_owned(), place.clone())));
        assert_eq!(
            told(json!([{ "language": "rust", "value": "fn a()" }, "words"])),
            Some(("```rust\nfn a()\n```\n\nwords".to_owned(), place.clone()))
        );
        assert_eq!(
            told(json!({ "kind": "markdown", "value": "b" })),
            Some(("b".to_owned(), place))
        );
        assert_eq!(told(json!("  ")), None);
        assert_eq!(super::told(&Value::Null, ""), None);
    }

    #[test]
    fn symbols_come_as_a_tree_or_as_a_list() {
        let tree = json!([{
            "name": "Split", "kind": 5, "range": range(0, 0, 9), "selectionRange": range(0, 6, 9),
            "children": [{ "name": "weigh", "kind": 6, "range": range(1, 0, 3) }],
        }]);
        let found = symbols(&tree, Path::new("/a.dart"));
        let told: Vec<_> = found
            .iter()
            .map(|it| (it.name.as_str(), it.depth, it.of.as_deref()))
            .collect();
        assert_eq!(told, [("Split", 0, None), ("weigh", 1, Some("Split"))]);
        let list = json!([{
            "name": "weigh", "kind": 6, "containerName": "Split",
            "location": { "uri": "file:///b.dart", "range": range(4, 2, 7) },
        }]);
        let found = symbols(&list, Path::new("/a.dart"));
        assert_eq!(found[0].target.path, Path::new("/b.dart"));
        assert_eq!(found[0].of.as_deref(), Some("Split"));
    }

    #[test]
    fn mistakes_stand_in_order_and_say_their_weight() {
        let told = json!([
            { "range": range(1, 0, 1), "message": "later", "severity": 2, "code": 7 },
            { "range": range(0, 1, 2), "message": "first", "source": "rustc", "code": "E1" },
            { "range": range(0, 1, 2), "message": "first", "source": "rustc", "code": "E1" },
            { "message": "nowhere" },
        ]);
        let found = mistakes(&told, "abc\nd\n");
        assert_eq!(found.len(), 2);
        assert_eq!(
            (found[0].place.clone(), found[0].weight),
            (1..2, Weight::Error)
        );
        assert_eq!(found[1].place, 4..5);
        assert_eq!(found[1].code.as_deref(), Some("7"));
    }
}
