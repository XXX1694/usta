use std::ops::Range;
use std::path::{Path, PathBuf};

use ade_files::{Span, Spans};
use serde_json::Value;

use crate::error::LspError;
use crate::place::{Lines, Position, heard_range};
use crate::uri;

const MOST_OFFERS: usize = 5_000;
const SNIPPET: u64 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub label: String,
    pub detail: Option<String>,
    pub filter: String,
    pub sort: String,
    pub kind: u64,
    pub put: Put,
    pub(crate) raw: Value,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Put {
    pub old: Option<Range<usize>>,
    pub new: String,
    pub is_a_snippet: bool,
    pub also: Vec<Span>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offers {
    pub all: Vec<Offer>,
    pub is_incomplete: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewritten {
    pub path: PathBuf,
    pub edits: Vec<(Range<Position>, String)>,
}

fn word(value: &Value, name: &str) -> Option<String> {
    Some(value.get(name)?.as_str()?.to_owned())
}

pub(crate) fn spans(edits: Option<&Value>, lines: &Lines<'_>) -> Vec<Span> {
    let edits = edits.and_then(Value::as_array).into_iter().flatten();
    let span = |edit: &Value| {
        Some(Span {
            old: lines.range(&heard_range(edit.get("range")?)?),
            new: word(edit, "newText")?,
        })
    };
    edits.filter_map(span).collect()
}

fn offer(raw: &Value, usual: &Value, lines: &Lines<'_>) -> Option<Offer> {
    let label = word(raw, "label")?;
    let edit = raw.get("textEdit");
    let range = edit.and_then(|edit| edit.get("range").or_else(|| edit.get("replace")));
    let of_all = usual.get("editRange");
    let range = range.or_else(|| of_all?.get("replace").or(of_all));
    let new = edit
        .and_then(|edit| word(edit, "newText"))
        .or_else(|| word(raw, "textEditText"))
        .or_else(|| word(raw, "insertText"))
        .unwrap_or_else(|| label.clone());
    let format = raw
        .get("insertTextFormat")
        .or_else(|| usual.get("insertTextFormat"));
    let details = raw.get("labelDetails");
    let detail = details.and_then(|it| word(it, "description").or_else(|| word(it, "detail")));
    Some(Offer {
        detail: detail.or_else(|| word(raw, "detail")),
        filter: word(raw, "filterText").unwrap_or_else(|| label.clone()),
        sort: word(raw, "sortText").unwrap_or_else(|| label.clone()),
        kind: raw.get("kind").and_then(Value::as_u64).unwrap_or(0),
        put: Put {
            old: range.and_then(heard_range).map(|range| lines.range(&range)),
            new,
            is_a_snippet: format.and_then(Value::as_u64) == Some(SNIPPET),
            also: spans(raw.get("additionalTextEdits"), lines),
        },
        raw: raw.clone(),
        label,
    })
}

pub(crate) fn offers(answer: &Value, text: &str) -> Offers {
    let lines = Lines::of(text);
    let items = answer.get("items").unwrap_or(answer);
    let usual = answer.get("itemDefaults").unwrap_or(&Value::Null);
    let all = items.as_array().into_iter().flatten().take(MOST_OFFERS);
    Offers {
        all: all.filter_map(|raw| offer(raw, usual, &lines)).collect(),
        is_incomplete: answer.get("isIncomplete").and_then(Value::as_bool) == Some(true),
    }
}

pub(crate) fn formed(answer: &Value, text: &str) -> Spans {
    let spans = spans(Some(answer), &Lines::of(text));
    Spans::new(spans, text).unwrap_or_default()
}

pub(crate) fn rewritten(answer: &Value) -> Result<Vec<Rewritten>, LspError> {
    let edit = |edit: &Value| Some((heard_range(edit.get("range")?)?, word(edit, "newText")?));
    let edits = |edits: &Value| -> Vec<(Range<Position>, String)> {
        let edits = edits.as_array().into_iter().flatten();
        edits.filter_map(edit).collect()
    };
    let changes = answer.get("documentChanges").and_then(Value::as_array);
    let mut told = changes.into_iter().flatten();
    if told.any(|change| change.get("kind").is_some()) {
        return Err(LspError::MovesFiles);
    }
    let documents = changes.into_iter().flatten().filter_map(|change| {
        let address = change.pointer("/textDocument/uri")?.as_str()?;
        Some((address.to_owned(), edits(change.get("edits")?)))
    });
    let mut all: Vec<(String, Vec<_>)> = documents.collect();
    if all.is_empty() {
        let changes = answer.get("changes").and_then(Value::as_object);
        let changes = changes.into_iter().flatten();
        all = changes
            .map(|(address, told)| (address.clone(), edits(told)))
            .collect();
    }
    let rewritten = all.into_iter().filter_map(|(address, edits)| {
        let path = uri::path(&address)?;
        (!edits.is_empty()).then_some(Rewritten { path, edits })
    });
    Ok(rewritten.collect())
}

impl Rewritten {
    pub fn spans(&self, text: &str) -> Option<Spans> {
        let lines = Lines::of(text);
        let spans = self.edits.iter().map(|(place, new)| Span {
            old: lines.range(place),
            new: new.clone(),
        });
        Spans::new(spans.collect(), text).ok()
    }

    pub fn is_of(&self, path: &Path) -> bool {
        self.path == path
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn range(from: usize, to: usize) -> Value {
        json!({
            "start": { "line": 0, "character": from },
            "end": { "line": 0, "character": to },
        })
    }

    #[test]
    fn an_offer_says_what_to_put_in_one_of_many_ways() {
        let text = "\u{1f389} Has";
        let answer = json!({
            "isIncomplete": true,
            "itemDefaults": { "editRange": range(3, 6), "insertTextFormat": 2 },
            "items": [
                { "label": "HashMap", "detail": "std", "sortText": "1",
                  "additionalTextEdits": [{ "range": range(0, 0), "newText": "use a;\n" }] },
                { "label": "a", "insertText": "b($1)", "insertTextFormat": 1 },
                { "label": "c", "textEdit": { "insert": range(3, 4), "replace": range(3, 5), "newText": "d" } },
                { "nothing": true },
            ],
        });
        let Offers { all, is_incomplete } = offers(&answer, text);
        assert!(is_incomplete && all.len() == 3);
        let first = &all[0];
        assert_eq!(
            (first.put.old.clone(), first.put.new.as_str()),
            (Some(5..8), "HashMap")
        );
        assert!(first.put.is_a_snippet && !all[1].put.is_a_snippet);
        assert_eq!(first.put.also[0].new, "use a;\n");
        assert_eq!((first.sort.as_str(), all[1].sort.as_str()), ("1", "a"));
        assert_eq!(all[1].put.new, "b($1)");
        assert_eq!(
            (all[2].put.old.clone(), all[2].put.new.as_str()),
            (Some(5..7), "d")
        );
        assert_eq!(offers(&json!([{ "label": "x" }]), text).all.len(), 1);
        assert_eq!(offers(&Value::Null, text), Offers::default());
    }

    #[test]
    fn a_rename_is_told_by_documents_or_by_addresses() {
        let edit = json!([{ "range": range(0, 3), "newText": "sum" }]);
        let by_documents = json!({ "documentChanges": [
            { "textDocument": { "uri": "file:///a.rs", "version": 1 }, "edits": edit },
            { "kind": "rename", "oldUri": "file:///a", "newUri": "file:///b" },
        ]});
        let by_addresses = json!({ "changes": { "file:///a.rs": edit } });
        for answer in [by_documents, by_addresses] {
            let found = rewritten(&answer).unwrap();
            assert_eq!(found.len(), 1);
            assert!(found[0].is_of(Path::new("/a.rs")));
            let spans = found[0].spans("abc d").unwrap();
            assert_eq!(spans.apply("abc d").unwrap(), "sum d");
        }
        assert!(rewritten(&Value::Null).unwrap().is_empty());
        let moves = json!({ "documentChanges": [
            { "kind": "rename", "oldUri": "file:///a.rs", "newUri": "file:///b.rs" },
        ] });
        assert_eq!(rewritten(&moves), Err(LspError::MovesFiles));
    }
}
