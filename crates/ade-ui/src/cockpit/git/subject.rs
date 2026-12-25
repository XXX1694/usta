use ade_core::{RowKind, SessionId, TaskSession, TimelineItem, TraceEvent, TracePayload};

use super::GitView;
use super::stays_here::stays_here;
use crate::cockpit::Cockpit;
use crate::cockpit::state::rests;

const LONGEST: usize = 60;
const FEWEST_WORDS: usize = 2;
const SMALL_WORD: usize = 3;
const CUT: char = '…';
const NOT_A_TASK: [char; 2] = ['/', '<'];
const MENTION: char = '@';
const QUOTE: char = '"';
const GOES_ON: char = '\\';
const PICTURE: &str = "[Image #";
const PICTURE_ENDS: char = ']';
const ENDS: [char; 5] = ['.', '!', '?', ',', ':'];
const CONSENTS: [&str; 20] = [
    "ok",
    "okay",
    "yes",
    "yep",
    "yeah",
    "no",
    "nope",
    "sure",
    "thanks",
    "continue",
    "proceed",
    "да",
    "нет",
    "ок",
    "окей",
    "давай",
    "ага",
    "хорошо",
    "спасибо",
    "продолжай",
];
const FAILURES: [&str; 6] = [
    "error",
    "warning",
    "fatal",
    "panic",
    "exception",
    "traceback",
];

#[derive(Clone, Debug, PartialEq, Eq)]
enum Named {
    Task(String),
    Withheld,
    Nothing,
}

fn without_what_is_beside(line: &str) -> &str {
    let mut rest = line.trim_start();
    loop {
        let bare = rest.strip_prefix(MENTION).unwrap_or(rest);
        let quoted = bare.strip_prefix(QUOTE);
        let is_mention = bare.len() < rest.len();
        let after = if let Some(path) = quoted.filter(|path| is_mention || leads_away(path)) {
            path.split_once(QUOTE)
        } else if is_mention {
            let mention = bare.split_once(char::is_whitespace);
            mention.filter(|(path, _)| !path.ends_with(GOES_ON))
        } else if let Some(picture) = rest.strip_prefix(PICTURE) {
            picture.split_once(PICTURE_ENDS)
        } else {
            return rest;
        };
        let Some((_, after)) = after else {
            return "";
        };
        rest = after.trim_start();
    }
}

fn leads_away(path: &str) -> bool {
    path.starts_with(['/', '~'])
}

fn names_no_task(words: &[&str]) -> bool {
    let Some(first) = words.first() else {
        return true;
    };
    let is_failure = |part: &str| FAILURES.iter().any(|failure| part.ends_with(failure));
    let plain = first.to_lowercase();
    let mut parts = plain.split(|letter: char| !letter.is_alphanumeric());
    let opens = parts.next().unwrap_or_default();
    let is_small = |word: &&str| word.chars().count() <= SMALL_WORD;
    let says_little = words.len() == FEWEST_WORDS && words.iter().all(is_small);
    CONSENTS.contains(&opens) || is_failure(opens) || says_little
}

fn named(asked: &str) -> Named {
    let Some(line) = asked.lines().find(|line| !line.trim().is_empty()) else {
        return Named::Nothing;
    };
    if line.trim_start().starts_with(NOT_A_TASK) {
        return Named::Nothing;
    }
    let line = without_what_is_beside(line).trim_end();
    if stays_here(line) {
        return Named::Withheld;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() < FEWEST_WORDS || names_no_task(&words) {
        return Named::Nothing;
    }
    shortened(&words).map_or(Named::Nothing, Named::Task)
}

fn shortened(words: &[&str]) -> Option<String> {
    let mut length = 0;
    let mut kept = words
        .iter()
        .take_while(|word| {
            length += word.chars().count() + 1;
            length <= LONGEST + 1
        })
        .count();
    if kept < words.len() {
        let hangs = |word: &&&str| word.chars().count() <= SMALL_WORD;
        kept -= words[..kept].iter().rev().take_while(hangs).count();
    }
    let line = words[..kept].join(" ");
    (kept >= FEWEST_WORDS).then(|| line.trim_end_matches(ENDS).to_owned())
}

fn text_of(prompt: &TraceEvent) -> &str {
    match &prompt.payload {
        TracePayload::Text { text } => text,
        _ => &prompt.summary,
    }
}

impl Cockpit {
    pub fn can_commit(&self) -> bool {
        self.shown_session().is_some_and(|id| self.has_edits(id))
    }

    pub(crate) fn has_edits(&self, id: SessionId) -> bool {
        let git = self
            .state
            .session(id)
            .and_then(|session| self.git_of(session));
        git.is_some_and(|git| !git.files.is_empty())
    }

    pub fn commit_subject(&self, session: &TaskSession) -> Option<String> {
        let git = self.git_of(session)?;
        let committed = git.snapshot.committed_at;
        let is_of_one_task = rests(session.agent_status) && self.worked_alone(session, git);
        if !is_of_one_task || git.private_file().is_some() {
            return None;
        }
        let items = self.state.timeline(session.id)?.items();
        let turns = turns_since(items, committed);
        let turn = turns.iter().find(|turn| turn.edits).or(turns.last())?;
        let task = turn.task.as_ref()?;
        let is_own = session.given_title.is_none() && turn.asked == session.prompt;
        let title = Some(&session.title).filter(|title| is_own && !title.ends_with(CUT));
        match title.map(|title| named(title)) {
            Some(Named::Task(title)) => Some(title),
            _ => Some(task.clone()),
        }
    }

    fn worked_alone(&self, session: &TaskSession, git: &GitView) -> bool {
        let is_beside = |other: &TaskSession| {
            let shares = |other: &GitView| other.snapshot.root == git.snapshot.root;
            let is_here = other.project_root == session.project_root
                || self.git_of(other).is_some_and(|other| shares(other));
            other.id != session.id && is_here
        };
        let mut others = self.state.sessions().iter();
        !others.any(|other| is_beside(other) && left_work(other, git.snapshot.committed_at))
    }
}

fn left_work(session: &TaskSession, committed: Option<i64>) -> bool {
    let since = |committed| session.updated_at.timestamp() > committed;
    session.is_active() || (session.diff.files > 0 && committed.is_none_or(since))
}

struct Turn<'a> {
    asked: &'a str,
    task: Option<String>,
    edits: bool,
}

fn edits(item: &TimelineItem) -> bool {
    match item {
        TimelineItem::Row(row) => row.events_of(RowKind::Edit).next().is_some(),
        TimelineItem::Subagent(subagent) => subagent.items().iter().any(edits),
        _ => false,
    }
}

fn turns_since(items: &[TimelineItem], committed: Option<i64>) -> Vec<Turn<'_>> {
    let mut turns = Vec::new();
    let mut has_edits = false;
    for item in items.iter().rev() {
        let TimelineItem::Prompt(prompt) = item else {
            has_edits |= edits(item);
            continue;
        };
        if committed.is_some_and(|committed| prompt.started_at.timestamp() <= committed) {
            break;
        }
        let asked = text_of(prompt);
        let task = match named(asked) {
            Named::Task(task) => Some(task),
            Named::Withheld => None,
            Named::Nothing => continue,
        };
        turns.push(Turn {
            asked,
            task,
            edits: std::mem::take(&mut has_edits),
        });
    }
    turns.reverse();
    turns
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ade_core::{SessionId, Stage, Timeline, TraceKind};
    use chrono::DateTime;

    use super::*;

    fn told(kind: TraceKind, said: &str, at: i64) -> Arc<TraceEvent> {
        let payload = match kind {
            TraceKind::FileEdit => TracePayload::FileEdit {
                path: said.to_owned(),
                added: 1,
                removed: 0,
                diff: String::new(),
            },
            _ => TracePayload::Text {
                text: said.to_owned(),
            },
        };
        let mut event = TraceEvent::new(SessionId::new(), Stage::Implementer, "claude", kind, said)
            .with_payload(payload);
        event.started_at = DateTime::from_timestamp(at, 0).unwrap();
        Arc::new(event)
    }

    fn subject(asked: &str) -> Option<String> {
        match named(asked) {
            Named::Task(task) => Some(task),
            Named::Withheld | Named::Nothing => None,
        }
    }

    #[test]
    fn a_commit_is_named_after_what_was_asked_since_the_last_one() {
        let timeline = Timeline::from_events([
            told(TraceKind::Prompt, "Count the items", 10),
            told(TraceKind::FileEdit, "cart.js", 11),
            told(TraceKind::Prompt, "What is left to do", 20),
            told(TraceKind::Prompt, "Add the tax", 30),
            told(TraceKind::FileEdit, "tax.js", 31),
        ]);
        let named = |committed: Option<i64>| {
            let turns = turns_since(timeline.items(), committed);
            let edited = turns.into_iter().find(|turn| turn.edits);
            edited.and_then(|turn| turn.task)
        };
        assert_eq!(named(None).as_deref(), Some("Count the items"));
        assert_eq!(named(Some(15)).as_deref(), Some("Add the tax"));
        assert_eq!(named(Some(35)), None);
    }

    #[test]
    fn a_task_becomes_one_short_line() {
        for (asked, named) in [
            ("Fix the cart.", Some("Fix the cart")),
            (
                "\n  Make the page dark!\nand the menu",
                Some("Make the page dark"),
            ),
            ("@cart.js:3 rename this", Some("rename this")),
            (
                "Посчитай товары в корзине",
                Some("Посчитай товары в корзине"),
            ),
            (
                "Find every place where the total of the cart is counted twice and repair it",
                Some("Find every place where the total of the cart is counted"),
            ),
            (
                "Посчитай сумму всех товаров в корзине и покажи её на странице page",
                Some("Посчитай сумму всех товаров в корзине и покажи"),
            ),
            ("yes", None),
            ("/compact now", None),
            ("<task-notification> done", None),
            ("", None),
        ] {
            assert_eq!(subject(asked).as_deref(), named, "{asked}");
        }
    }

    #[test]
    fn what_should_stay_on_this_mac_names_no_commit() {
        for asked in [
            "Use sk-ant-api03-AbCdEf1234567890 as the key of the shop",
            "Log in as anna@example.com with password hunter2 and fix it",
            "Log in with the password hunter2 and fix it",
            "Войди с паролем hunter2 и почини вход",
            "Put the token AbCd1234EfGh into the config",
            "Fix /Users/anna/Secret/app.log and the parser",
            "Fix the parser of ~/Secret and the log",
            "Compare it with ../other-shop and repair it",
            "Open file:///Users/anna/notes and repair it",
            "Read C:\\Users\\anna\\notes and repair it",
            "Make it look like https://claude.ai please",
            "Make it look like client-acme.com please",
            "Open http://localhost:5173 and repair the menu",
            "Send the logs to 10.0.12.7 every hour",
            "Send the logs to db-prod.acme.cloud every hour",
            "Run it with DB_PASS=qwertyuiop and repair it",
            "Use qwertyuiopasdfghjklzxcvbnm for the shop",
            "Call the shop at +7 701 123 45 67 when it breaks",
            "Make the page \u{202e}dark for everyone",
            "Make the page \u{7}dark for everyone",
        ] {
            assert_eq!(subject(asked), None, "{asked}");
        }
    }

    #[test]
    fn what_names_no_task_names_no_commit() {
        for asked in [
            "ok, do it",
            "да, давай",
            "Да, так и сделай пожалуйста",
            "yes please go on",
            "do it",
            "error[E0308]: mismatched types",
            "TypeError: total is not a function",
            "[Image #1]",
            "@/Users/anna/Client\\ Acme notes.md fix the typos",
        ] {
            assert_eq!(subject(asked), None, "{asked}");
        }
    }

    #[test]
    fn what_was_put_beside_the_words_is_left_out() {
        for (asked, named) in [
            (
                "\"/Users/anna/Client Acme/release notes.md\" fix the typos here",
                "fix the typos here",
            ),
            (
                "@\"/Users/anna/Client Acme notes.md\" fix the typos here",
                "fix the typos here",
            ),
            (
                "[Image #1] [Image #2] Make the header like this",
                "Make the header like this",
            ),
            (
                "@cart.js \"/Users/anna/Client Acme/a b.md\" count the tax",
                "count the tax",
            ),
        ] {
            assert_eq!(subject(asked).as_deref(), Some(named), "{asked}");
        }
    }
}
