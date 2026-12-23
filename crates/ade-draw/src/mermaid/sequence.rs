use std::collections::HashMap;

use super::text::{after_word, plain};
use super::{Line, Read, Unread};
use crate::model::{Actor, Kind, Sequence, Step};

const ARROWS: [(&str, bool); 10] = [
    ("-->>", true),
    ("->>", false),
    ("--x", true),
    ("--)", true),
    ("-->", true),
    ("-x", false),
    ("-)", false),
    ("->", false),
    ("<<-->>", true),
    ("<<->>", false),
];
const OPENS: [&str; 7] = ["loop", "alt", "opt", "par", "critical", "break", "rect"];
const IGNORED: [&str; 6] = [
    "activate",
    "deactivate",
    "autonumber",
    "links",
    "link",
    "destroy",
];

#[derive(Default)]
struct Reader {
    sequence: Sequence,
    actors: HashMap<String, usize>,
    open: Vec<bool>,
    title: Option<String>,
}

pub(super) fn read(lines: &[Line<'_>]) -> Read<(Option<String>, Sequence)> {
    let mut reader = Reader::default();
    for line in lines {
        let text = line.text.trim_end_matches(';').trim();
        reader.line(text).ok_or_else(|| Unread::at(line))?;
    }
    if !reader.open.is_empty() {
        return Err(Unread::all("the diagram is not finished"));
    }
    Ok((reader.title, reader.sequence))
}

impl Reader {
    fn line(&mut self, text: &str) -> Option<()> {
        let text = after_word(text, "create").unwrap_or(text);
        for (word, kind) in [("participant", None), ("actor", Some(Kind::Person))] {
            if let Some(rest) = after_word(text, word) {
                let (id, name) = rest.split_once(" as ").unwrap_or((rest, rest));
                let at = self.actor(id.trim());
                self.sequence.actors[at] = Actor {
                    name: plain(name),
                    kind,
                };
                return Some(());
            }
        }
        if let Some(title) = after_word(text, "title") {
            self.title = Some(plain(title.trim_start_matches(':')));
            return Some(());
        }
        if IGNORED.iter().any(|word| after_word(text, word).is_some()) {
            return Some(());
        }
        if let Some(rest) = after_word(text, "Note").or_else(|| after_word(text, "note")) {
            return self.note(rest);
        }
        if after_word(text, "box").is_some() {
            self.open.push(false);
            return Some(());
        }
        if let Some((word, rest)) = OPENS
            .iter()
            .find_map(|word| Some((*word, after_word(text, word)?)))
        {
            let is_drawn = word != "rect";
            self.open.push(is_drawn);
            if is_drawn {
                self.sequence.steps.push(Step::Open {
                    word: word.to_owned(),
                    text: plain(rest),
                });
            }
            return Some(());
        }
        if let Some(rest) = ["else", "and", "option"]
            .iter()
            .find_map(|word| after_word(text, word))
        {
            self.sequence.steps.push(Step::Else { text: plain(rest) });
            return Some(());
        }
        if text == "end" {
            if self.open.pop()? {
                self.sequence.steps.push(Step::Close);
            }
            return Some(());
        }
        self.message(text)
    }

    fn actor(&mut self, id: &str) -> usize {
        if let Some(at) = self.actors.get(id) {
            return *at;
        }
        let at = self.sequence.actors.len();
        self.actors.insert(id.to_owned(), at);
        self.sequence.actors.push(Actor {
            name: plain(id),
            kind: None,
        });
        at
    }

    fn message(&mut self, text: &str) -> Option<()> {
        let (ends, words) = text.split_once(':').unwrap_or((text, ""));
        let (at, arrow, reply) = ARROWS
            .iter()
            .filter_map(|(arrow, reply)| Some((ends.find(arrow)?, *arrow, *reply)))
            .min_by_key(|(at, arrow, _)| (*at, std::cmp::Reverse(arrow.len())))?;
        let from = ends[..at].trim();
        let to = ends[at + arrow.len()..]
            .trim()
            .trim_start_matches(['+', '-'])
            .trim();
        if from.is_empty() || to.is_empty() {
            return None;
        }
        let (from, to) = (self.actor(from), self.actor(to));
        self.sequence.steps.push(Step::Message {
            from,
            to,
            text: plain(words),
            reply,
            matters: false,
        });
        Some(())
    }

    fn note(&mut self, rest: &str) -> Option<()> {
        let (place, words) = rest.split_once(':')?;
        let ids = ["right of", "left of", "over"]
            .iter()
            .find_map(|word| after_word(place.trim(), word))?;
        let mut ends = ids.split(',').map(str::trim);
        let from = self.actor(ends.next()?);
        let to = ends.next().map_or(from, |id| self.actor(id));
        self.sequence.steps.push(Step::Note {
            from,
            to,
            text: plain(words),
        });
        Some(())
    }
}
