use std::sync::Arc;

use ade_files::Spans;
use serde_json::Value;

use crate::ask::{Mistake, mistakes};
use crate::book::{MOST_COMPARED, Page};

pub(super) struct Counted {
    of: Option<Arc<str>>,
    told: Value,
}

impl Counted {
    pub(super) fn on(page: Option<&Page>, version: Option<i64>, told: Value) -> Option<Self> {
        let of = match page {
            Some(page) => Some(page.text_of(version)?),
            None => None,
        };
        Some(Self { of, told })
    }

    pub(super) fn text(&self) -> Option<Arc<str>> {
        self.of.clone()
    }

    pub(super) fn mistakes_in(&self, text: &str) -> Vec<Mistake> {
        let Some(of) = self.of.as_deref().filter(|of| *of != text) else {
            return mistakes(&self.told, text);
        };
        let mut counted = mistakes(&self.told, of);
        if counted.is_empty() || of.len().max(text.len()) > MOST_COMPARED {
            return Vec::new();
        }
        let edits = Spans::between(of, text);
        for one in &mut counted {
            one.place = edits.carry_range(&one.place);
        }
        counted
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::json;

    use super::*;
    use crate::book::Book;

    fn words(counted: &Counted, text: &str) -> Vec<String> {
        let all = counted.mistakes_in(text);
        all.iter()
            .map(|one| text[one.place.clone()].to_owned())
            .collect()
    }

    #[test]
    fn what_was_counted_on_one_text_is_told_in_the_places_of_another() {
        let path = Path::new("/work/a.rs");
        let told = json!([{
            "range": {
                "start": { "line": 1, "character": 0 },
                "end": { "line": 1, "character": 3 },
            },
            "message": "bad!",
        }]);
        let (was, now) = ("fn a() {}\nbad;\n", "// above\nfn a() {}\nbad\n;\n");
        let mut book = Book::default();
        book.opens(path, was.into());
        let first = Counted::on(book.page(path), Some(1), told.clone()).unwrap();
        book.changes(path, now.into(), false);
        assert_eq!(words(&first, was), ["bad"]);
        assert_eq!(words(&first, now), ["bad"], "it went with its word");
        let late = Counted::on(book.page(path), Some(1), told.clone()).unwrap();
        assert_eq!(words(&late, now), ["bad"], "an answer that came late");
        let unknown = Counted::on(None, Some(1), told.clone()).unwrap();
        assert_eq!(unknown.text(), None, "of a file that is not open");
        assert_eq!(
            words(&unknown, now),
            ["fn "],
            "only the disk knows its text"
        );
        for turn in 0..9 {
            book.changes(path, format!("{turn}\n").into(), false);
        }
        let forgotten = Counted::on(book.page(path), Some(1), told).unwrap();
        let oldest = forgotten.text();
        assert_eq!(oldest.as_deref(), Some("0\n"), "the oldest that is kept");
    }
}
