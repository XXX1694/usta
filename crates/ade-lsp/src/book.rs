use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_files::Spans;
use serde_json::{Value, json};

use crate::place::Lines;
use crate::recipe::Tongue;
use crate::uri;

const MOST_PIECES: usize = 200;
pub(crate) const MOST_COMPARED: usize = 4 * 1024 * 1024;
const PAST_TEXTS: usize = 8;
const FIRST: i64 = 1;
const LARGE: usize = 1024 * 1024;

#[derive(Clone, Debug)]
pub(crate) struct Page {
    pub(crate) text: Arc<str>,
    pub(crate) version: i64,
    before: VecDeque<(i64, Arc<str>)>,
}

#[derive(Debug, Default)]
pub(crate) struct Book(BTreeMap<PathBuf, Page>);

impl Page {
    pub(crate) fn text_of(&self, version: Option<i64>) -> Option<Arc<str>> {
        let earlier = version.filter(|version| (FIRST..self.version).contains(version));
        let Some(earlier) = earlier else {
            return Some(Arc::clone(&self.text));
        };
        let mut before = self.before.iter();
        let (_, text) = before.find(|(known, _)| *known >= earlier)?;
        Some(Arc::clone(text))
    }

    fn turns(&mut self, text: Arc<str>) {
        let most = match self.text.len() > LARGE {
            true => 1,
            false => PAST_TEXTS,
        };
        let before = std::mem::replace(&mut self.text, text);
        self.before.push_back((self.version, before));
        let too_many = self.before.len().saturating_sub(most);
        self.before.drain(..too_many);
        self.version += 1;
    }

    fn opened(&self, path: &Path) -> Value {
        json!({ "textDocument": {
            "uri": uri::of(path),
            "languageId": Tongue::id_of(path),
            "version": self.version,
            "text": *self.text,
        }})
    }
}

fn pieces(before: &str, now: &str) -> Option<Vec<Value>> {
    if before.len().max(now.len()) > MOST_COMPARED {
        return None;
    }
    let spans = Spans::between(before, now);
    if spans.iter().len() > MOST_PIECES {
        return None;
    }
    let lines = Lines::of(before);
    let piece = |span: &ade_files::Span| {
        json!({
            "range": {
                "start": lines.position(span.old.start).told(),
                "end": lines.position(span.old.end).told(),
            },
            "text": span.new,
        })
    };
    let mut pieces: Vec<Value> = spans.iter().map(piece).collect();
    pieces.reverse();
    Some(pieces)
}

impl Book {
    pub(crate) fn page(&self, path: &Path) -> Option<&Page> {
        self.0.get(path)
    }

    pub(crate) fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.0.keys()
    }

    pub(crate) fn opens(&mut self, path: &Path, text: Arc<str>) -> Option<Value> {
        if self.0.contains_key(path) {
            return None;
        }
        let page = Page {
            text,
            version: FIRST,
            before: VecDeque::new(),
        };
        let told = page.opened(path);
        self.0.insert(path.to_owned(), page);
        Some(told)
    }

    pub(crate) fn changes(
        &mut self,
        path: &Path,
        text: Arc<str>,
        only_whole: bool,
    ) -> Option<Value> {
        let page = self.0.get_mut(path).filter(|page| page.text != text)?;
        let pieces = match only_whole {
            true => None,
            false => pieces(&page.text, &text),
        };
        let pieces = pieces.unwrap_or_else(|| vec![json!({ "text": *text })]);
        page.turns(text);
        Some(json!({
            "textDocument": { "uri": uri::of(path), "version": page.version },
            "contentChanges": pieces,
        }))
    }

    pub(crate) fn closes(&mut self, path: &Path) -> Option<Value> {
        self.0.remove(path)?;
        Some(json!({ "textDocument": { "uri": uri::of(path) } }))
    }

    pub(crate) fn everything(&self) -> Vec<Value> {
        self.0
            .iter()
            .map(|(path, page)| page.opened(path))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::heard_range;

    fn applied(text: &str, told: &Value) -> String {
        let mut text = text.to_owned();
        for piece in told["contentChanges"].as_array().unwrap() {
            let new = piece["text"].as_str().unwrap();
            match piece.get("range") {
                Some(range) => {
                    let range = heard_range(range).unwrap();
                    let range = Lines::of(&text).range(&range);
                    text.replace_range(range, new);
                }
                None => new.clone_into(&mut text),
            }
        }
        text
    }

    #[test]
    fn a_server_that_applies_the_pieces_has_the_same_text() {
        let path = Path::new("/work/a.rs");
        let texts = [
            "one\ntwo \u{1f389} two\nthree\n",
            "zero\none\ntwo \u{1f389} more two\nthree",
            "\u{446}\u{435}\u{43d}\u{430}\n",
            "",
            "one\n",
        ];
        let mut book = Book::default();
        assert!(book.opens(path, texts[0].into()).is_some());
        assert!(book.opens(path, texts[0].into()).is_none(), "it is open");
        let mut there = texts[0].to_owned();
        for (at, text) in texts.iter().enumerate().skip(1) {
            let told = book.changes(path, (*text).into(), false).unwrap();
            there = applied(&there, &told);
            assert_eq!(there, *text);
            assert_eq!(told["textDocument"]["version"], at + 1);
        }
        assert!(book.changes(path, "one\n".into(), false).is_none());
        let whole = book.changes(path, "two\n".into(), true).unwrap();
        assert!(whole["contentChanges"][0].get("range").is_none());
        let page = book.page(path).unwrap();
        let text_of = |page: &Page, version| page.text_of(version).map(|text| text.to_string());
        assert_eq!(text_of(page, Some(5)).as_deref(), Some("one\n"));
        assert_eq!(text_of(page, None).as_deref(), Some("two\n"));
        assert_eq!(text_of(page, Some(6)).as_deref(), Some("two\n"));
        assert_eq!(
            text_of(page, Some(0)).as_deref(),
            Some("two\n"),
            "none of ours"
        );
        let late = text_of(page, Some(2));
        assert_eq!(late.as_deref(), Some(texts[1]), "a slow server is late");
        for turn in 0..PAST_TEXTS {
            book.changes(path, format!("{turn}\n").into(), false)
                .unwrap();
        }
        let page = book.page(path).unwrap();
        let oldest = text_of(page, Some(6));
        assert_eq!(oldest.as_deref(), Some("two\n"), "the oldest that is kept");
        let forgotten = text_of(page, Some(1));
        assert_eq!(forgotten.as_deref(), Some("two\n"), "it stands for it");
        assert!(book.closes(path).is_some() && book.page(path).is_none());
    }
}
