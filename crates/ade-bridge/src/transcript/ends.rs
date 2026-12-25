use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use chrono::{DateTime, TimeDelta, Utc};
use serde::Deserialize;
use serde_json::Value;

use super::{PIECE, squeezed, words_of_the_person};
use crate::paste::without_paste_marks;

const SAME_MOMENT: TimeDelta = TimeDelta::seconds(2);
const SAME_MESSAGE: TimeDelta = TimeDelta::seconds(15);
const ASSISTANT: &str = "assistant";
const USER: &str = "user";

#[derive(Deserialize)]
struct Link {
    #[serde(rename = "type", default)]
    kind: String,
    uuid: Option<String>,
    #[serde(rename = "parentUuid", default)]
    parent: Option<String>,
    #[serde(default)]
    timestamp: Option<DateTime<Utc>>,
    #[serde(rename = "isSidechain", default)]
    is_aside: Option<bool>,
    #[serde(rename = "isMeta", default)]
    is_meta: Option<bool>,
    #[serde(default)]
    message: Option<Spoken>,
}

#[derive(Deserialize)]
struct Spoken {
    #[serde(default)]
    content: Value,
}

struct Before {
    parent: Option<String>,
    is_an_answer: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Match {
    Words,
    Moment,
}

fn matches(link: &Link, wanted: &str, said_at: DateTime<Utc>) -> Option<Match> {
    let is_the_persons = link.kind == USER && link.is_meta != Some(true);
    let message = link.message.as_ref().filter(|_| is_the_persons)?;
    let said = words_of_the_person(&message.content)?;
    let apart = (link.timestamp? - said_at).abs();
    let is_the_same = squeezed(&without_paste_marks(&said)) == wanted;
    match is_the_same {
        true => (apart <= SAME_MESSAGE).then_some(Match::Words),
        false => (apart <= SAME_MOMENT).then_some(Match::Moment),
    }
}

fn answer_above(known: &HashMap<String, Before>, from: Option<String>) -> Option<String> {
    let mut here = from?;
    for _ in 0..=known.len() {
        let before = known.get(&here)?;
        if before.is_an_answer {
            return Some(here);
        }
        here = before.parent.clone()?;
    }
    None
}

pub fn answer_before(
    transcript: &Path,
    message: &str,
    said_at: DateTime<Utc>,
) -> io::Result<Option<String>> {
    let wanted = squeezed(message);
    let mut lines = BufReader::with_capacity(PIECE, File::open(transcript)?);
    let mut known = HashMap::new();
    let mut line = Vec::new();
    let mut of_the_moment = None;
    while lines.read_until(b'\n', &mut line)? > 0 {
        let link = serde_json::from_slice::<Link>(&line).ok();
        line.clear();
        let Some(link) = link.filter(|link| link.is_aside != Some(true)) else {
            continue;
        };
        match matches(&link, &wanted, said_at) {
            Some(Match::Words) => return Ok(answer_above(&known, link.parent)),
            Some(Match::Moment) if of_the_moment.is_none() => {
                of_the_moment = answer_above(&known, link.parent.clone());
            }
            _ => {}
        }
        if let Some(uuid) = link.uuid {
            let before = Before {
                parent: link.parent,
                is_an_answer: link.kind == ASSISTANT,
            };
            known.insert(uuid, before);
        }
    }
    Ok(of_the_moment)
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use serde_json::json;

    use super::*;

    const FIRST: &str = "2026-12-26T10:00:00Z";
    const SECOND: &str = "2026-12-26T10:05:00Z";

    fn at(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    fn talk() -> tempfile::NamedTempFile {
        let line = |kind: &str, uuid: &str, parent: Option<&str>, when: &str, content: Value| {
            json!({ "type": kind, "uuid": uuid, "parentUuid": parent, "timestamp": when,
                "isSidechain": false, "message": { "role": kind, "content": content } })
        };
        let result = json!([{ "type": "tool_result", "content": "Now in euros" }]);
        let mut aside = line("assistant", "x", Some("a2"), SECOND, json!("elsewhere"));
        aside["isSidechain"] = json!(true);
        let lines = [
            json!({ "type": "queue-operation", "sessionId": "s" }),
            line("user", "u1", None, FIRST, json!("Add them up")),
            line(
                "assistant",
                "a1",
                Some("u1"),
                FIRST,
                json!([{ "type": "tool_use" }]),
            ),
            line("user", "r1", Some("a1"), FIRST, result),
            line(
                "assistant",
                "a2",
                Some("r1"),
                FIRST,
                json!([{ "type": "text", "text": "Done" }]),
            ),
            json!({ "type": "system", "uuid": "s1", "parentUuid": "a2", "timestamp": FIRST }),
            aside,
            line(
                "user",
                "u2",
                Some("s1"),
                SECOND,
                json!([{ "type": "text", "text": "Now in  euros" }]),
            ),
            line("assistant", "a3", Some("u2"), SECOND, json!("In euros")),
        ];
        let mut file = tempfile::NamedTempFile::new().unwrap();
        for line in lines {
            writeln!(file, "{line}").unwrap();
        }
        writeln!(file, "not a line of json").unwrap();
        file
    }

    #[test]
    fn the_talk_ends_with_the_answer_above_the_message() {
        let file = talk();
        let late = at(SECOND) + TimeDelta::seconds(9);
        let found = answer_before(file.path(), "Now in euros", late).unwrap();
        assert_eq!(found.as_deref(), Some("a2"));
        let of_the_moment = answer_before(file.path(), "/goal in euros", at(SECOND)).unwrap();
        assert_eq!(
            of_the_moment.as_deref(),
            Some("a2"),
            "a command is written otherwise"
        );
    }

    #[test]
    fn a_message_that_is_not_there_is_not_guessed() {
        let file = talk();
        let much_later = at(SECOND) + TimeDelta::minutes(3);
        assert_eq!(
            answer_before(file.path(), "Now in euros", much_later).unwrap(),
            None
        );
        assert_eq!(
            answer_before(file.path(), "Add them up", at(FIRST)).unwrap(),
            None
        );
        assert!(answer_before(Path::new("/nowhere/at.jsonl"), "", at(FIRST)).is_err());
    }
}
