use chrono::{DateTime, TimeDelta, Utc};

use crate::ids::SessionId;
use crate::trace::{TraceEvent, TracePayload};

const SLACK: TimeDelta = TimeDelta::seconds(2);
const SHORTEST_HASH: usize = 7;
const SHORTEST_SUBJECT: usize = 6;
const MAKING: [&str; 4] = ["commit", "merge", "cherry-pick", "revert"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Claim {
    Named,
    Told,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitCommand {
    pub session: SessionId,
    pub command: String,
    pub said: String,
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
}

impl GitCommand {
    pub fn of(event: &TraceEvent) -> Option<Self> {
        let TracePayload::Command {
            command, output, ..
        } = &event.payload
        else {
            return None;
        };
        let makes = command.contains("git") && MAKING.iter().any(|word| command.contains(word));
        makes.then_some(())?;
        Some(Self {
            session: event.session_id,
            command: command.clone(),
            said: output.clone(),
            from: event.started_at,
            to: event.finished_at?,
        })
    }

    pub fn window(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        (self.from - SLACK, self.to + SLACK)
    }

    pub fn made(&self, hash: &str, subject: &str, at: DateTime<Utc>) -> Option<Claim> {
        let (from, to) = self.window();
        if at < from || at > to {
            return None;
        }
        if self.hashes().any(|told| hash.starts_with(told)) {
            return Some(Claim::Told);
        }
        let named = subject.len() >= SHORTEST_SUBJECT && self.command.contains(subject);
        named.then_some(Claim::Named)
    }

    pub(crate) fn subject_told(&self) -> Option<&str> {
        self.made_lines().last().map(|(_, subject)| subject)
    }

    fn hashes(&self) -> impl Iterator<Item = &str> {
        self.made_lines().map(|(hash, _)| hash)
    }

    fn made_lines(&self) -> impl Iterator<Item = (&str, &str)> {
        self.said.lines().filter_map(|line| {
            let (inside, subject) = line.trim_start().strip_prefix('[')?.split_once(']')?;
            let (_, hash) = inside.rsplit_once(' ')?;
            let is_hash = hash.len() >= SHORTEST_HASH
                && hash.bytes().all(|letter| letter.is_ascii_hexdigit());
            is_hash.then_some((hash, subject.trim()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Stage;
    use crate::trace::TraceKind;

    const HASH: &str = "1b00913c0ffee000000000000000000000000000";

    fn ran(command: &str, output: &str) -> TraceEvent {
        let from = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        let ended = Some(from + TimeDelta::seconds(3));
        TraceEvent::new(
            SessionId::new(),
            Stage::Direct,
            "claude",
            TraceKind::Command,
            command,
        )
        .with_payload(TracePayload::Command {
            command: command.to_owned(),
            exit_code: None,
            output: output.to_owned(),
        })
        .with_timestamps(from, ended)
    }

    fn at(seconds: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000 + seconds, 0).unwrap()
    }

    #[test]
    fn git_tells_the_hash_of_what_it_made() {
        for said in [
            "[first-day 1b00913] feat: a tree\n 2 files changed",
            "[main (root-commit) 1b00913] first",
            "ok\n[detached HEAD 1b00913c0] feat: a tree",
        ] {
            let command = GitCommand::of(&ran("git commit -F words.txt", said)).unwrap();
            assert_eq!(command.made(HASH, "other", at(2)), Some(Claim::Told));
            assert_eq!(command.made(HASH, "other", at(60)), None, "another time");
            assert_eq!(command.made("ffff", "other", at(2)), None);
        }
    }

    #[test]
    fn a_quiet_commit_is_known_by_its_words_and_its_second() {
        let line = "git add -A && git commit -qm 'feat: a tree of commits'";
        let command = GitCommand::of(&ran(line, "")).unwrap();
        let subject = "feat: a tree of commits";
        assert_eq!(command.made(HASH, subject, at(1)), Some(Claim::Named));
        assert_eq!(command.made(HASH, subject, at(-30)), None);
        assert_eq!(command.made(HASH, "fix: other", at(1)), None);
        assert_eq!(command.made(HASH, "git", at(1)), None, "too short to tell");
    }

    #[test]
    fn a_command_that_makes_no_commit_or_still_runs_proves_nothing() {
        assert_eq!(GitCommand::of(&ran("git status", "[a 1b00913] b")), None);
        assert_eq!(GitCommand::of(&ran("cargo test", "")), None);
        let mut running = ran("git commit -m 'feat: a tree'", "");
        running.finished_at = None;
        assert_eq!(GitCommand::of(&running), None);
    }
}
