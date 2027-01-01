mod described;

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use ade_core::stays_here::{names_a_sign_in, stays_here};
use ade_core::timeline::target_of;
use ade_core::{RowKind, SessionId, TaskSession, TimelineItem, TraceEvent, TracePayload, enclosed};

use self::described::described;
use super::GitView;
use crate::cockpit::Cockpit;
use crate::cockpit::state::rests;

const LONGEST: usize = 72;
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
pub struct CommitWords {
    pub subject: String,
    pub request: Option<String>,
}

impl CommitWords {
    pub(crate) fn with_the_request(&self, written: Option<&str>) -> Option<String> {
        let request = self.request.as_deref()?;
        let line = written.unwrap_or(&self.subject);
        if line.contains('\n') {
            return None;
        }
        let (first, rest) = request.split_once('\n').unwrap_or((request, ""));
        let under = match first.trim_end_matches(ENDS) == line {
            true => rest.trim_start(),
            false => request,
        };
        (!under.is_empty()).then(|| format!("{line}\n\n{under}"))
    }
}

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

fn lines_of(asked: &str) -> Option<Vec<&str>> {
    let lines = enclosed::opened(asked).words.lines();
    let lines: Vec<&str> = lines
        .map(|line| without_what_is_beside(line).trim_end())
        .collect();
    let is_private = |line: &&str| stays_here(line) || names_a_sign_in(line);
    (!lines.iter().any(is_private)).then_some(lines)
}

fn whole(asked: &str) -> Option<String> {
    let Named::Task(subject) = named(asked) else {
        return None;
    };
    let lines = lines_of(asked)?;
    let words = |text: &str| text.split_whitespace().count();
    let all: usize = lines.iter().map(|line| words(line)).sum();
    (all > words(&subject)).then(|| lines.join("\n").trim().to_owned())
}

fn under_what_was_done(asked: &str) -> Option<String> {
    let Named::Task(_) = named(asked) else {
        return None;
    };
    lines_of(asked).map(|lines| lines.join("\n").trim().to_owned())
}

fn text_of(said: &TraceEvent) -> &str {
    match &said.payload {
        TracePayload::Text { text } => text,
        _ => &said.summary,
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
        git.is_some_and(|git| git.has_a_commit())
    }

    fn turn_to_commit(&self, session: &TaskSession, changed: &[&str]) -> Option<Turn<'_>> {
        let git = self.git_of(session)?;
        let committed = git.snapshot.committed_at;
        let is_of_one_task = rests(session.agent_status) && self.worked_alone(session, git);
        if !is_of_one_task || git.private_file().is_some() {
            return None;
        }
        let items = self.state.timeline(session.id)?.items();
        let work = Work {
            root: &git.snapshot.root,
            opened: &session.project_root,
        };
        to_commit(turns_since(items, committed), changed, &work)
    }

    pub(in crate::cockpit) fn commit_words(&self, session: &TaskSession) -> Option<CommitWords> {
        let files = self.git_of(session).into_iter().flat_map(|git| &git.files);
        let changed: Vec<&str> = files.map(|file| file.path.as_str()).collect();
        let turn = self.turn_to_commit(session, &changed)?;
        let told = turn.answered.and_then(|answer| described(answer, &changed));
        if let Some(subject) = told {
            let request = under_what_was_done(turn.asked);
            return Some(CommitWords { subject, request });
        }
        let task = turn.task.as_ref()?;
        let is_own = session.given_title.is_none() && turn.asked == session.prompt;
        let title = Some(&session.title).filter(|title| is_own && !title.ends_with(CUT));
        let subject = match title.map(|title| named(title)) {
            Some(Named::Task(title)) => title,
            _ => task.clone(),
        };
        Some(CommitWords {
            subject,
            request: whole(turn.asked),
        })
    }

    fn worked_alone(&self, session: &TaskSession, git: &GitView) -> bool {
        let is_beside = |other: &TaskSession| {
            let shares = |other: &GitView| other.snapshot.root == git.snapshot.root;
            let is_here = other.project_root == session.project_root
                || self.git_of(other).is_some_and(|other| shares(other));
            other.id != session.id && is_here
        };
        let mut others = self.state.sessions().iter();
        !others.any(|other| {
            is_beside(other)
                && !self.has_handed_all_in(other)
                && left_work(other, git.snapshot.committed_at)
        })
    }
}

fn left_work(session: &TaskSession, committed: Option<i64>) -> bool {
    let since = |committed| session.updated_at.timestamp() > committed;
    session.is_active() || (session.diff.files > 0 && committed.is_none_or(since))
}

struct Turn<'a> {
    asked: &'a str,
    task: Option<String>,
    edited: Vec<&'a str>,
    answered: Option<&'a str>,
}

fn edited_by(item: &TimelineItem) -> Vec<&str> {
    match item {
        TimelineItem::Row(row) => {
            let edits = row.events_of(RowKind::Edit);
            edits
                .map(|edit| target_of(edit).unwrap_or_default())
                .collect()
        }
        TimelineItem::Subagent(subagent) => subagent.items().iter().flat_map(edited_by).collect(),
        _ => Vec::new(),
    }
}

struct Work<'a> {
    root: &'a Path,
    opened: &'a Path,
}

fn plain(path: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                plain.pop();
            }
            other => plain.push(other),
        }
    }
    plain
}

impl Work<'_> {
    fn path_in_git(&self, edited: &str) -> Option<PathBuf> {
        let whole = plain(&self.opened.join(edited));
        let is_one_folder = self.opened.file_name() == self.root.file_name();
        let as_opened = || whole.strip_prefix(self.opened).ok();
        let under_git = whole.strip_prefix(self.root).ok();
        let inside = under_git.or_else(|| as_opened().filter(|_| is_one_folder));
        inside.map(Path::to_path_buf)
    }
}

fn to_commit<'a>(mut turns: Vec<Turn<'a>>, changed: &[&str], work: &Work<'_>) -> Option<Turn<'a>> {
    let changed: HashSet<&Path> = changed.iter().map(|file| Path::new(*file)).collect();
    let is_in_it = |edited: &&str| {
        let path = work.path_in_git(edited);
        path.is_some_and(|path| changed.contains(path.as_path()))
    };
    let still_there = turns
        .iter()
        .position(|turn| turn.edited.iter().any(is_in_it));
    if let Some(at) = still_there {
        return Some(turns.swap_remove(at));
    }
    let worked = turns.iter().position(|turn| !turn.edited.is_empty());
    let at = worked.or(turns.len().checked_sub(1))?;
    let turn = turns.swap_remove(at);
    Some(Turn {
        answered: None,
        ..turn
    })
}

fn turns_since(items: &[TimelineItem], committed: Option<i64>) -> Vec<Turn<'_>> {
    let mut turns = Vec::new();
    let mut said = None;
    let mut closed: Option<Option<&str>> = None;
    let mut files = Vec::new();
    for item in items.iter().rev() {
        let prompt = match item {
            TimelineItem::Prompt(prompt) => prompt,
            TimelineItem::Text(answer) => {
                said = said.or(Some(text_of(answer)));
                continue;
            }
            other => {
                let paths = edited_by(other);
                if !paths.is_empty() {
                    closed.get_or_insert(said);
                    files.extend(paths);
                }
                continue;
            }
        };
        if committed.is_some_and(|committed| prompt.started_at.timestamp() <= committed) {
            break;
        }
        said = None;
        let asked = text_of(prompt);
        let task = match named(asked) {
            Named::Task(task) => Some(task),
            Named::Withheld => None,
            Named::Nothing => continue,
        };
        turns.push(Turn {
            asked,
            task,
            edited: std::mem::take(&mut files),
            answered: closed.take().flatten(),
        });
    }
    turns.reverse();
    turns
}

#[cfg(test)]
mod tests;
