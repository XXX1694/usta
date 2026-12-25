use ade_core::forge::{Author, Note, Standing, Thread, named, uncovered};
use chrono::{DateTime, Utc};
use serde::Deserialize;

const LONGEST_NOTE: usize = 8 * 1024;

#[derive(Deserialize)]
pub(super) struct RawAuthor {
    pub(super) username: String,
}

#[derive(Deserialize)]
struct Position {
    new_path: Option<String>,
    new_line: Option<u32>,
    old_line: Option<u32>,
}

#[derive(Deserialize)]
struct RawNote {
    body: String,
    author: RawAuthor,
    created_at: DateTime<Utc>,
    #[serde(default)]
    system: bool,
    #[serde(default)]
    resolvable: bool,
    #[serde(default)]
    resolved: bool,
    position: Option<Position>,
}

#[derive(Deserialize)]
pub(super) struct Discussion {
    id: String,
    notes: Vec<RawNote>,
}

pub(super) fn author(raw: &RawAuthor, me: Option<&str>) -> Author {
    let is_me = me.is_some_and(|me| me.eq_ignore_ascii_case(&raw.username));
    Author {
        login: named(&raw.username),
        standing: match is_me {
            true => Standing::Me,
            false => Standing::Outsider,
        },
    }
}

fn note(raw: RawNote, me: Option<&str>) -> Note {
    let mut shown = uncovered(&raw.body);
    if shown.text.len() > LONGEST_NOTE {
        let end = shown.text.floor_char_boundary(LONGEST_NOTE);
        shown.text.truncate(end);
        shown.text.push('…');
    }
    Note {
        author: author(&raw.author, me),
        text: shown.text,
        hid_something: shown.hid_something,
        url: None,
        at: raw.created_at,
    }
}

impl Discussion {
    fn is_a_question(&self) -> bool {
        self.notes
            .iter()
            .any(|note| note.resolvable && !note.system)
    }

    fn is_resolved(&self) -> bool {
        let mut asked = self.notes.iter().filter(|note| note.resolvable);
        asked.all(|note| note.resolved)
    }

    fn thread(self, me: Option<&str>) -> Thread {
        let is_resolved = self.is_resolved();
        let place = self.notes.iter().find_map(|note| note.position.as_ref());
        let path = place.and_then(|place| place.new_path.as_deref().map(named));
        let line = place.and_then(|place| place.new_line.or(place.old_line));
        let said = self.notes.into_iter().filter(|note| !note.system);
        Thread {
            id: named(&self.id),
            path,
            line,
            is_outdated: false,
            is_resolved,
            notes: said.map(|raw| note(raw, me)).collect(),
        }
    }
}

pub(super) fn threads(all: Vec<Discussion>, me: Option<&str>) -> Vec<Thread> {
    let asked = all.into_iter().filter(Discussion::is_a_question);
    asked.map(|talk| talk.thread(me)).collect()
}
