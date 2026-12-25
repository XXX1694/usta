use std::path::Path;
use std::sync::Arc;

use ade_files::{Span, Spans};
use ade_git::line_changes;
use chrono::{DateTime, Local};

use super::Disk;

const MOST_SHOWN: usize = 40;

#[derive(Clone, Debug)]
pub(crate) struct Past {
    pub(crate) at: DateTime<Local>,
    pub(crate) text: Arc<str>,
    pub(crate) lines: usize,
}

impl Disk {
    pub(in crate::editor) fn past_of(&self, path: &Path, now: &str) -> Vec<Past> {
        let mut past: Vec<Past> = Vec::new();
        for version in self.kept.versions(path) {
            let Some(opened) = version.opened() else {
                continue;
            };
            let is_known = past.iter().any(|known| known.text == opened.text);
            if is_known || *opened.text == *now {
                continue;
            }
            let changes = line_changes(&opened.text, now);
            let lines = changes.iter().map(|it| it.old.len().max(it.new.len()));
            past.push(Past {
                at: version.at.into(),
                lines: lines.sum(),
                text: opened.text,
            });
            if past.len() == MOST_SHOWN {
                break;
            }
        }
        past
    }
}

pub(in crate::editor) fn turned_into(now: &str, then: &str) -> Option<Spans> {
    let same = |(one, other): &(char, char)| one == other;
    let ahead = now.chars().zip(then.chars()).take_while(same);
    let start: usize = ahead.map(|(letter, _)| letter.len_utf8()).sum();
    let (left, wanted) = (&now[start..], &then[start..]);
    let behind = left.chars().rev().zip(wanted.chars().rev());
    let end: usize = behind
        .take_while(same)
        .map(|(letter, _)| letter.len_utf8())
        .sum();
    let span = Span {
        old: start..now.len() - end,
        new: wanted[..wanted.len() - end].to_owned(),
    };
    Spans::new(vec![span], now).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_differs_is_turned_into_the_earlier_text() {
        for (now, then) in [
            ("one\ntwo\n", "one\n2\ntwo\n"),
            ("aa", "a"),
            ("a", "aa"),
            ("\u{436}\u{437}", "\u{436}\u{438}"),
            ("", "x"),
            ("same", "same"),
        ] {
            let turned = turned_into(now, then).unwrap();
            assert_eq!(turned.apply(now).as_deref(), Some(then));
        }
    }
}
