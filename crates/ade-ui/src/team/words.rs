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

const STARTING: &str = "Starting";
const WORKING: &str = "Working";
const THINKING: &str = "Thinking";
pub(super) const DONE: &str = "Done";
const MOST_WAITED: usize = 2;
const NO_REPORT: &str = "Ended without a report";
const STOPPED: &str = "Stopped";
pub(super) const NO_REASON: &str = "Stopped without saying why";
pub(super) const MAIN: &str = "Main agent";
const LEAD_WORKS: &str = "Main agent at work";
pub(super) const YOU: &str = "You";
pub(super) const AN_AGENT: &str = "An agent";
pub(super) const EVERYONE: &str = "Everyone";
pub(super) const REPLAY: &str = "Replay";
pub(super) const PLAY_AGAIN: &str = "See how the work went, from the start";
pub(super) const TREE: &str = "Tree";
pub(super) const IN_TIME: &str = "Time";
pub(super) const BACK_TO_NOW: &str = "Back to now";
pub(super) const NEEDS_YOU: &str = "Needs you";
const LEAD_DECIDES: &str = "The main agent decides what to do next.";
const OUTER_DECIDES: &str = "The agent above it decides what to do next.";
const GLYPH: f32 = 7.4;
pub(super) const FOUND: &str = "What the check found";
pub(super) const NOT_DELIVERED: &str = "not delivered";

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
    let own: Vec<_> = member.waits_for().iter().copied().map(Some).collect();
    match own.len() {
        0..=MOST_WAITED => format!("Waits for {}", cast.together(&own)),
        many => format!("Waits for {}", counted(many, "agent")),
    }
}

pub(super) fn now(member: &Member, cast: &Cast) -> String {
    cast.near(&does(member, cast))
}

pub(super) fn spoken(member: &Member, cast: &Cast) -> String {
    let (word, act) = (standing(member), now(member, cast));
    let state = match member.standing() {
        Standing::Done | Standing::Failed if act != word => format!("{word}: {act}"),
        _ => act,
    };
    match member.task() {
        "" => state,
        task => format!("{task}, {state}"),
    }
}

fn step(label: &RowLabel) -> String {
    let more = label.code.as_ref().map(|code| format!(" {code}"));
    let more = more.or(label.note.as_ref().map(|note| format!(" · {note}")));
    format!("{}{}", label.text, more.unwrap_or_default())
}

pub(super) fn report(member: &Member) -> Option<String> {
    let report = member.report().map(|(_, text)| text);
    let told = report.or(member.said()).map(first_words);
    told.filter(|told| !told.is_empty())
}

fn does(member: &Member, cast: &Cast) -> String {
    match member.standing() {
        Standing::Starts => STARTING.to_owned(),
        Standing::Works if member.is_one_of_several() => WORKING.to_owned(),
        Standing::Works => match (member.doing(), member.said()) {
            (Some((label, _)), _) => step(label),
            (None, Some(said)) => first_words(said),
            (None, None) => THINKING.to_owned(),
        },
        Standing::AsksYou => match member.asks().first().map(|ask| &ask.what) {
            Some(What::Ask(ask)) => format!("{NEEDS_YOU}: {}", ask.what),
            _ => NEEDS_YOU.to_owned(),
        },
        Standing::Waits => waits(member, cast),
        Standing::Done => report(member).unwrap_or_else(|| DONE.to_owned()),
        Standing::Failed => {
            let why = member.fault().map(first_words).or_else(|| report(member));
            why.unwrap_or_else(|| NO_REASON.to_owned())
        }
        Standing::Stopped => STOPPED.to_owned(),
        Standing::Left => NO_REPORT.to_owned(),
    }
}

pub(super) fn span(length: TimeDelta) -> String {
    let seconds = length.num_seconds().max(0).unsigned_abs();
    clock(Duration::from_secs(seconds))
}

pub(super) fn tick(length: TimeDelta) -> String {
    let seconds = length.num_seconds();
    let (hours, minutes) = (seconds / 3_600, seconds / 60 % 60);
    match (hours, minutes, seconds % 60) {
        (0, 0, seconds) => format!("{seconds}s"),
        (0, minutes, 0) => format!("{minutes}m"),
        (0, minutes, seconds) => format!("{minutes}m {seconds}s"),
        (hours, 0, _) => format!("{hours}h"),
        (hours, minutes, _) => format!("{hours}h {minutes}m"),
    }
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
    pub(super) first: String,
    pub(super) rest: Vec<String>,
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
    let of = |standing: fn(Standing) -> bool, what: &str| part(count(picture, standing), what);
    let asks = who_asks(picture);
    let verb = if asks == 1 { "needs you" } else { "need you" };
    let done = of(|it| it == Standing::Done, "done");
    let left = of(|it| it == Standing::Left, "without a report");
    let stopped = part(picture.stopped(), "stopped");
    let failed = of(|it| it == Standing::Failed, "failed");
    if picture.is_over() {
        let lead = picture.main.standing();
        let is_broken = failed.is_some() || left.is_some() || lead == Standing::Failed;
        let was_stopped = stopped.is_some() || lead == Standing::Stopped;
        let word = match (is_broken, was_stopped) {
            (true, _) => "Ended in",
            (false, true) => "Stopped after",
            (false, false) => "All done in",
        };
        let done = done.filter(|_| is_broken || was_stopped);
        return Headline {
            first: format!("{word} {}", span(picture.took())),
            rest: [failed, left, stopped, done]
                .into_iter()
                .flatten()
                .collect(),
        };
    }
    let open = [
        part(asks, verb),
        part(picture.busy(), "at work"),
        of(|it| it == Standing::Waits, "waiting"),
    ];
    let mut open = open.into_iter().flatten();
    let first = open.next().unwrap_or_else(|| LEAD_WORKS.to_owned());
    let over = [failed, left, stopped, done].into_iter().flatten();
    Headline {
        first,
        rest: open.chain(over).collect(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Urgent {
    pub(super) told: String,
    pub(super) command: Option<String>,
    pub(super) next: Option<String>,
    pub(super) is_asked: bool,
}

impl Urgent {
    fn told(told: impl Into<String>) -> Self {
        Self {
            told: told.into(),
            command: None,
            next: None,
            is_asked: false,
        }
    }

    pub(super) fn near(self, cast: &Cast) -> Self {
        Self {
            told: cast.near(&self.told),
            command: self.command.map(|command| cast.near(&command)),
            ..self
        }
    }

    pub(super) fn whole(&self) -> String {
        match &self.command {
            Some(command) => format!("{} {command}", self.told),
            None => self.told.clone(),
        }
    }
}

fn wish(tool: Option<&str>, what: &str, is_question: bool) -> Urgent {
    let wants = |verb: &str| Urgent::told(format!("Wants to {verb} {what}"));
    match tool {
        _ if what.is_empty() => Urgent::told(NEEDS_YOU),
        _ if is_question => Urgent::told(what),
        Some("Bash") => Urgent {
            command: Some(what.to_owned()),
            ..Urgent::told("Wants to run")
        },
        Some("Edit" | "MultiEdit" | "NotebookEdit") => wants("edit"),
        Some("Write") => wants("write"),
        Some("WebFetch") => wants("open"),
        Some("WebSearch") => wants("search the web for"),
        Some(tool) => Urgent::told(format!("Wants to use {tool}: {what}")),
        None => Urgent::told(format!("{NEEDS_YOU}: {what}")),
    }
}

fn asked(wish: Urgent) -> Urgent {
    Urgent {
        is_asked: true,
        ..wish
    }
}

pub(super) fn in_the_row(member: &Member, cast: &Cast) -> String {
    match member.standing() {
        Standing::Waits => format!("Waits for {}", counted(member.waits_for().len(), "agent")),
        _ => now(member, cast),
    }
}

fn failure(member: &Member, picture: &Picture) -> Urgent {
    let said = member.fault().map(first_words);
    let cause = said.as_deref().and_then(Cause::told_by);
    let words = cause.map(|cause| told_as(&Trouble::new(cause), picture.at));
    let outer = member.launched_by();
    let is_led = picture.who(outer).is_some_and(Member::is_open);
    let next = match (&words, is_led) {
        (_, true) if outer.is_some() => Some(OUTER_DECIDES.to_owned()),
        (_, true) => Some(LEAD_DECIDES.to_owned()),
        (Some(words), false) => Some(words.advice.clone()),
        (None, false) => None,
    };
    let why = words.map(|words| words.headline).or(said);
    Urgent {
        next: next.filter(|next| !next.is_empty()),
        ..Urgent::told(why.unwrap_or_else(|| NO_REASON.to_owned()))
    }
}

pub(super) fn urgent(member: &Member, picture: &Picture, tool: Option<&str>) -> Option<Urgent> {
    match member.standing() {
        Standing::AsksYou => match member.asks().first().map(|ask| &ask.what) {
            Some(What::Ask(ask)) => Some(asked(wish(tool, &ask.what, ask.is_question))),
            _ => Some(asked(Urgent::told(NEEDS_YOU))),
        },
        Standing::Failed => Some(failure(member, picture)),
        _ => None,
    }
}

fn lines(text: &str, width: f32) -> usize {
    let row = (width / GLYPH).max(8.0);
    (text.chars().count() as f32 / row).ceil() as usize
}

pub(super) fn urgent_lines(member: &Member, picture: &Picture, width: f32) -> usize {
    let told = urgent(member, picture, Some("Bash"));
    told.map_or(0, |told| {
        lines(&told.whole(), width).clamp(1, team::URGENT_LINES)
    })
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
