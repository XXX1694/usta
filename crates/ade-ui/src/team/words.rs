use std::time::Duration;

use ade_core::team::{Answer, Member, What};
use ade_core::{Cause, Party, Picture, RowLabel, Standing, Trouble, Word, WordKind};
use chrono::{DateTime, TimeDelta, Utc};

use super::who::Cast;
use crate::craft::clock;
use crate::format::{counted, tokens};
use crate::session::first_words;
use crate::tokens::team;
use crate::trouble::told as told_as;

pub(super) const STARTING: &str = "Starting";
pub(super) const WORKING: &str = "Working";
pub(super) const THINKING: &str = "Thinking";
pub(super) const DONE: &str = "Done";
pub(super) const NO_REPORT: &str = "Ended without a report";
pub(super) const STOPPED: &str = "Stopped";
pub(super) const NO_REASON: &str = "Stopped without saying why";
pub(super) const MAIN: &str = "Main agent";
pub(super) const LEAD_WORKS: &str = "Main agent at work";
pub(super) const YOU: &str = "You";
pub(super) const AN_AGENT: &str = "An agent";
pub(super) const EVERYONE: &str = "Everyone";
pub(super) const REPLAY: &str = "Replay";
pub(super) const PLAY_AGAIN: &str = "See how the work went, from the start";
pub(super) const BACK_TO_NOW: &str = "Back to now";
pub(super) const NEEDS_YOU: &str = "Needs you";
const LEAD_DECIDES: &str = "The main agent decides what to do next.";
const OUTER_DECIDES: &str = "The agent above it decides what to do next.";
const GLYPH: f32 = 7.4;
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

    fn near(self, cast: &Cast) -> Self {
        Self {
            text: cast.near(&self.text),
            code: self.code.map(|code| cast.near(&code)),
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
        Standing::Starts | Standing::Works => WORKING,
        Standing::AsksYou => NEEDS_YOU,
        Standing::Waits => "Waiting",
        Standing::Done => DONE,
        Standing::Failed => "Failed",
        Standing::Stopped => STOPPED,
        Standing::Left => NO_REPORT,
    }
}

fn waits(member: &Member, cast: &Cast) -> String {
    match member.waits_for() {
        [only] => format!("Waits for: {}", cast.name(Some(*only))),
        many => format!("Waits for {}", counted(many.len(), "agent")),
    }
}

pub(super) fn now(member: &Member, cast: &Cast) -> Said {
    does(member, cast).near(cast)
}

pub(super) fn last_act(member: &Member, cast: &Cast) -> Option<Said> {
    let (label, _) = member.doing()?;
    Some(Said::step(label).near(cast))
}

pub(super) fn spoken(member: &Member, cast: &Cast) -> String {
    let (word, act) = (standing(member), now(member, cast).whole());
    match member.standing() {
        Standing::Done | Standing::Failed if act != word => format!("{word}: {act}"),
        _ => act,
    }
}

fn does(member: &Member, cast: &Cast) -> Said {
    let report = || {
        let report = member.report().map(|(_, text)| text);
        report.or(member.said()).map(first_words)
    };
    match member.standing() {
        Standing::Starts => Said::plain(STARTING),
        Standing::Works if member.is_one_of_several() => Said::plain(WORKING),
        Standing::Works => match (member.doing(), member.said()) {
            (Some((label, _)), _) => Said::step(label),
            (None, Some(said)) => Said::plain(first_words(said)),
            (None, None) => Said::plain(THINKING),
        },
        Standing::AsksYou => match member.asks().first().map(|ask| &ask.what) {
            Some(What::Ask(ask)) => Said {
                text: format!("{NEEDS_YOU}:"),
                code: Some(ask.what.clone()),
            },
            _ => Said::plain(NEEDS_YOU),
        },
        Standing::Waits => Said::plain(waits(member, cast)),
        Standing::Done => Said::plain(report().unwrap_or_else(|| DONE.to_owned())),
        Standing::Failed => {
            let why = member.fault().map(first_words).or_else(report);
            Said::plain(why.unwrap_or_else(|| NO_REASON.to_owned()))
        }
        Standing::Stopped => Said::plain(STOPPED),
        Standing::Left => Said::plain(NO_REPORT),
    }
}

pub(super) fn span(length: TimeDelta) -> String {
    let seconds = length.num_seconds().max(0).unsigned_abs();
    clock(Duration::from_secs(seconds))
}

pub(super) fn runs(member: &Member) -> Option<String> {
    let rounds = member.rounds();
    (rounds > 1 && !member.is_open()).then(|| counted(rounds, "run"))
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
    format!("{} context", tokens(count))
}

pub(super) fn price(dollars: f64) -> String {
    format!("The whole session has cost ${dollars:.2} so far")
}

pub(super) struct Headline {
    pub(super) bright: String,
    pub(super) quiet: String,
    pub(super) failed: Option<String>,
    pub(super) waits_for_you: bool,
}

pub(super) fn count(picture: &Picture, wanted: fn(Standing) -> bool) -> usize {
    let all = picture.members.iter().map(Member::standing);
    all.filter(|standing| wanted(*standing)).count()
}

pub(super) fn who_asks(picture: &Picture) -> usize {
    let lead = picture.main.standing() == Standing::AsksYou;
    count(picture, |it| it == Standing::AsksYou) + usize::from(lead)
}

pub(super) fn headline(picture: &Picture) -> Headline {
    let part = |count: usize, what: &str| (count > 0).then(|| format!("{count} {what}"));
    let asks = who_asks(picture);
    let verb = if asks == 1 { "needs you" } else { "need you" };
    let done = part(count(picture, |it| it == Standing::Done), "done");
    let left = part(
        count(picture, |it| it == Standing::Left),
        "without a report",
    );
    let stopped = part(count(picture, |it| it == Standing::Stopped), "stopped");
    let failed = part(count(picture, |it| it == Standing::Failed), "failed");
    let joined = |parts: Vec<Option<String>>| -> String {
        let told: Vec<String> = parts.into_iter().flatten().collect();
        told.join(", ")
    };
    if picture.is_over() {
        let lead = picture.main.standing();
        let is_broken = failed.is_some() || left.is_some() || lead == Standing::Failed;
        let was_stopped = stopped.is_some() || lead == Standing::Stopped;
        let is_whole = !is_broken && !was_stopped;
        let word = match (is_broken, was_stopped) {
            (true, _) => "Ended in",
            (false, true) => "Stopped after",
            (false, false) => "All done in",
        };
        return Headline {
            bright: format!("{word} {}", span(picture.took())),
            quiet: joined(vec![done.filter(|_| !is_whole), stopped, left]),
            failed,
            waits_for_you: false,
        };
    }
    let mut open = vec![
        part(asks, verb),
        part(picture.busy(), "at work"),
        part(count(picture, |it| it == Standing::Waits), "waiting"),
    ];
    let first = open.iter_mut().find_map(Option::take);
    open.extend([done, stopped, left]);
    Headline {
        bright: first.unwrap_or_else(|| LEAD_WORKS.to_owned()),
        quiet: joined(open),
        failed,
        waits_for_you: asks > 0,
    }
}

pub(super) enum Urgent {
    Asks(String),
    Failed { why: String, next: String },
}

impl Urgent {
    pub(super) fn near(self, cast: &Cast) -> Self {
        match self {
            Urgent::Asks(what) => Urgent::Asks(cast.near(&what)),
            Urgent::Failed { why, next } => Urgent::Failed {
                why: cast.near(&why),
                next,
            },
        }
    }
}

pub(super) fn urgent(member: &Member, picture: &Picture) -> Option<Urgent> {
    match member.standing() {
        Standing::AsksYou => match member.asks().first().map(|ask| &ask.what) {
            Some(What::Ask(ask)) => Some(Urgent::Asks(ask.what.clone())),
            _ => Some(Urgent::Asks(String::new())),
        },
        Standing::Failed => {
            let said = member.fault().map(first_words);
            let cause = said.as_deref().and_then(Cause::told_by);
            let words = cause.map(|cause| told_as(&Trouble::new(cause), picture.at));
            let outer = member.launched_by();
            let is_led = picture.who(outer).is_some_and(Member::is_open);
            let next = match (&words, is_led) {
                (_, true) if outer.is_some() => OUTER_DECIDES.to_owned(),
                (_, true) => LEAD_DECIDES.to_owned(),
                (Some(words), false) => words.advice.clone(),
                (None, false) => String::new(),
            };
            let why = words.map(|words| words.headline).or(said);
            Some(Urgent::Failed {
                why: why.unwrap_or_else(|| NO_REASON.to_owned()),
                next,
            })
        }
        _ => None,
    }
}

fn lines(text: &str, width: f32) -> usize {
    let row = (width / GLYPH).max(8.0);
    (text.chars().count() as f32 / row).ceil() as usize
}

pub(super) fn urgent_lines(member: &Member, picture: &Picture, width: f32) -> usize {
    let most = team::URGENT_LINES;
    match urgent(member, picture) {
        Some(Urgent::Asks(what)) => lines(&format!("{NEEDS_YOU}: {what}"), width).clamp(1, most),
        Some(Urgent::Failed { why, next }) => {
            (lines(&why, width).max(1) + lines(&next, width)).min(most + 1)
        }
        None => 0,
    }
}

pub(super) fn parties(word: &Word, cast: &Cast) -> (String, Option<String>) {
    let named = |party: &Party| match party {
        Party::You => YOU.to_owned(),
        Party::Main => MAIN.to_owned(),
        Party::Member(key) => cast.name(Some(*key)),
        Party::Stranger(name) if name.is_empty() || ade_core::deeds::is_an_id(name) => {
            AN_AGENT.to_owned()
        }
        Party::Stranger(name) => name.clone(),
    };
    let to = match word.kind {
        WordKind::Fault => None,
        _ => Some(named(&word.to)),
    };
    (named(&word.from), to)
}

pub(super) fn told(word: &Word, cast: &Cast) -> String {
    let line = match word.kind {
        WordKind::Report | WordKind::Fault => first_words(word.line()),
        WordKind::Task | WordKind::Message | WordKind::Ask => word.line().trim().to_owned(),
    };
    match (line.is_empty(), word.kind) {
        (false, _) => cast.near(&line),
        (true, WordKind::Fault) => NO_REASON.to_owned(),
        (true, _) => DONE.to_owned(),
    }
}

pub(super) fn is_said(word: &Word, picture: &Picture) -> bool {
    match (&word.kind, &word.entry.what) {
        (WordKind::Task, _) => false,
        (WordKind::Ask, What::Ask(ask)) => {
            let mut everyone = picture.members.iter().chain([&picture.main]);
            let is_open = everyone.any(|it| it.asks().iter().any(|open| open.id == word.id()));
            !is_open && ask.answer != Answer::Open
        }
        _ => true,
    }
}

pub(super) fn answered(word: &Word) -> Option<&'static str> {
    let What::Ask(ask) = &word.entry.what else {
        return None;
    };
    Some(match ask.answer {
        Answer::Open => return None,
        Answer::Given if ask.is_question => "answered",
        Answer::Given => "allowed",
        Answer::Refused => "denied",
        Answer::Dropped => "not answered",
    })
}
