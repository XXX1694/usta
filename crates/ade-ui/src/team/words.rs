use std::time::Duration;

use ade_core::team::Member;
use ade_core::{Party, Picture, RowLabel, Standing, Word, WordKind};
use chrono::{DateTime, TimeDelta, Utc};

use super::who::Cast;
use crate::craft::clock;
use crate::format::{counted, tokens};
use crate::session::first_words;

pub(super) const STARTING: &str = "Starting";
pub(super) const THINKING: &str = "Thinking";
pub(super) const DONE: &str = "Done";
pub(super) const NO_REPORT: &str = "Ended without a report";
pub(super) const NO_REASON: &str = "Stopped without saying why";
pub(super) const MAIN: &str = "Main agent";
pub(super) const LEAD_WORKS: &str = "Main agent at work";
pub(super) const YOU: &str = "You";
pub(super) const AN_AGENT: &str = "An agent";
pub(super) const EVERYONE: &str = "Everyone";
pub(super) const REPLAY: &str = "Play from the start";
pub(super) const BACK_TO_NOW: &str = "Back to now";
pub(super) const FOUND: &str = "What the check found";
pub(super) const NOT_DELIVERED: &str = "not delivered";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Said {
    pub(super) text: String,
    pub(super) code: Option<String>,
}

impl Said {
    fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            code: None,
        }
    }

    fn step(label: &RowLabel) -> Self {
        match (&label.code, &label.note) {
            (Some(code), _) => Self {
                text: label.text.clone(),
                code: Some(code.clone()),
            },
            (None, Some(note)) => Self::plain(format!("{} · {note}", label.text)),
            (None, None) => Self::plain(label.text.clone()),
        }
    }

    pub(super) fn whole(&self) -> String {
        match &self.code {
            Some(code) => format!("{} {code}", self.text),
            None => self.text.clone(),
        }
    }
}

pub(super) fn standing(member: &Member) -> &'static str {
    match member.standing() {
        Standing::Starts | Standing::Works => "Working",
        Standing::AsksYou => "Needs you",
        Standing::Waits => "Waiting",
        Standing::Done => DONE,
        Standing::Failed => "Failed",
        Standing::Left => NO_REPORT,
    }
}

fn waits(member: &Member, cast: &Cast) -> String {
    match member.waits_for() {
        [only] if cast.has_a_name(*only) => format!("Waits for {}", cast.name(Some(*only))),
        [only] => format!("Waits for: {}", cast.name(Some(*only))),
        many => format!("Waits for {}", counted(many.len(), "agent")),
    }
}

pub(super) fn now(member: &Member, cast: &Cast) -> Said {
    let report = || {
        let report = member.report().map(|(_, text)| text);
        report.or(member.said()).map(first_words)
    };
    match member.standing() {
        Standing::Starts => Said::plain(STARTING),
        Standing::Works => match (member.doing(), member.said()) {
            (Some((label, _)), _) => Said::step(label),
            (None, Some(said)) => Said::plain(said),
            (None, None) => Said::plain(THINKING),
        },
        Standing::AsksYou => match member.asks().first().map(|ask| &ask.what) {
            Some(ade_core::team::What::Ask(ask)) => Said {
                text: "Needs you:".to_owned(),
                code: Some(ask.what.clone()),
            },
            _ => Said::plain("Needs you"),
        },
        Standing::Waits => Said::plain(waits(member, cast)),
        Standing::Done => Said::plain(report().unwrap_or_else(|| DONE.to_owned())),
        Standing::Failed => {
            let why = member.fault().map(first_words).or_else(report);
            Said::plain(why.unwrap_or_else(|| NO_REASON.to_owned()))
        }
        Standing::Left => Said::plain(NO_REPORT),
    }
}

pub(super) fn span(length: TimeDelta) -> String {
    let seconds = length.num_seconds().max(0).unsigned_abs();
    clock(Duration::from_secs(seconds))
}

pub(super) fn stamp(length: TimeDelta) -> String {
    let seconds = length.num_seconds().max(0);
    let (hours, minutes) = (seconds / 3_600, seconds / 60 % 60);
    match hours {
        0 => format!("{minutes}:{:02}", seconds % 60),
        _ => format!("{hours}:{minutes:02}:{:02}", seconds % 60),
    }
}

pub(super) fn since(picture: &Picture, at: DateTime<Utc>) -> String {
    stamp(at - picture.began)
}

pub(super) fn cost(count: u64) -> String {
    format!("{} tokens", tokens(count))
}

pub(super) fn price(dollars: f64) -> String {
    format!("The whole session has cost ${dollars:.2} so far")
}

pub(super) struct Headline {
    pub(super) bright: String,
    pub(super) quiet: String,
    pub(super) waits_for_you: bool,
}

pub(super) fn headline(picture: &Picture) -> Headline {
    let count = |wanted: fn(Standing) -> bool| {
        let all = picture.members.iter().map(Member::standing);
        all.filter(|standing| wanted(*standing)).count()
    };
    let asks = count(|it| it == Standing::AsksYou)
        + usize::from(picture.main.standing() == Standing::AsksYou);
    let open = count(|it| it.is_open() && it != Standing::AsksYou);
    let done = count(|it| it == Standing::Done);
    let failed = count(|it| it == Standing::Failed);
    let left = count(|it| it == Standing::Left);
    let part = |count: usize, what: &str| (count > 0).then(|| format!("{count} {what}"));
    let joined = |parts: Vec<Option<String>>| -> String {
        let told: Vec<String> = parts.into_iter().flatten().collect();
        told.join(", ")
    };
    if picture.is_over() {
        let whole = failed + left == 0;
        let bright = if whole { "All done" } else { "Ended" };
        let took = span(picture.took());
        return Headline {
            bright: format!("{bright} in {took}"),
            quiet: joined(vec![
                part(done, "done").filter(|_| !whole),
                part(failed, "failed"),
                part(left, "without a report"),
            ]),
            waits_for_you: false,
        };
    }
    let verb = if asks == 1 { "needs you" } else { "need you" };
    let asking = part(asks, verb);
    let working = part(open, "at work");
    let (bright, rest) = match asking {
        Some(asking) => (asking, working),
        None => (working.unwrap_or_else(|| LEAD_WORKS.to_owned()), None),
    };
    Headline {
        bright,
        quiet: joined(vec![
            rest,
            part(done, "done"),
            part(failed, "failed"),
            part(left, "without a report"),
        ]),
        waits_for_you: asks > 0,
    }
}

pub(super) fn parties(word: &Word, cast: &Cast) -> (String, Option<String>) {
    let named = |party: &Party| match party {
        Party::You => YOU.to_owned(),
        Party::Main => MAIN.to_owned(),
        Party::Member(key) => cast.name(Some(*key)),
        Party::Stranger(name) if ade_core::deeds::is_an_id(name) => AN_AGENT.to_owned(),
        Party::Stranger(name) => name.clone(),
    };
    let to = match (word.kind, &word.to) {
        (WordKind::Fault, _) => None,
        (WordKind::Task, Party::Member(key)) => Some(cast.short(Some(*key))),
        (_, to) => Some(named(to)),
    };
    (named(&word.from), to)
}

pub(super) fn told(word: &Word) -> String {
    let line = match word.kind {
        WordKind::Report | WordKind::Fault => first_words(word.line()),
        WordKind::Task | WordKind::Message | WordKind::Ask => word.line().trim().to_owned(),
    };
    match (line.is_empty(), word.kind) {
        (false, _) => line,
        (true, WordKind::Fault) => NO_REASON.to_owned(),
        (true, _) => DONE.to_owned(),
    }
}
