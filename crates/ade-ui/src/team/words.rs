use std::time::Duration;

use ade_core::deeds::SHELL_TOOL;
use ade_core::team::{Answer, Member, What};
use ade_core::{Cause, EventId, Party, Picture, RowLabel, Standing, Trouble, Wish, Word, WordKind};
use ade_words::{self as say, figures};
use chrono::{DateTime, TimeDelta, Utc};

use super::who::Cast;
use crate::craft::clock;
use crate::format::tokens;
use crate::session::first_words;
use crate::tokens::team;
use crate::trouble::told as told_as;

const MOST_WAITED: usize = 2;

pub(super) fn standing(member: &Member) -> &'static str {
    match member.standing() {
        Standing::Starts | Standing::Works => say::crew::working(),
        Standing::AsksYou => say::crew::asks_you(),
        Standing::Waits => say::team::waiting(),
        Standing::Done => say::crew::is_done(),
        Standing::Failed => say::crew::has_failed(),
        Standing::Stopped => say::crew::was_stopped(),
        Standing::Left => say::crew::no_report(),
    }
}

fn waits(member: &Member, cast: &Cast) -> String {
    let own: Vec<_> = member.waits_for().iter().copied().map(Some).collect();
    match own.len() {
        1..=MOST_WAITED => say::team::waits_for(cast.together(&own)),
        _ => say::team::waits_for_agents().to_owned(),
    }
}

pub(super) fn waits_in_short(member: &Member) -> String {
    match member.waits_for().len() {
        0 => say::team::waits_for_agents().to_owned(),
        count => say::team::waits_for_so_many(count),
    }
}

pub(super) fn now(member: &Member, cast: &Cast) -> String {
    cast.near(&does(member, cast))
}

pub(super) fn spoken(member: &Member, cast: &Cast) -> String {
    let (word, act) = (standing(member), now(member, cast));
    let state = match member.standing() {
        Standing::Done | Standing::Failed if act != word => say::team::state_and_act(word, act),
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

pub(super) fn step_now(member: &Member) -> Option<EventId> {
    let says_a_step = member.standing() == Standing::Works && !member.is_one_of_several();
    member.doing().filter(|_| says_a_step)?;
    member.latest().map(|entry| entry.id)
}

fn does(member: &Member, cast: &Cast) -> String {
    match member.standing() {
        Standing::Starts => say::crew::starting().to_owned(),
        Standing::Works if member.is_one_of_several() => say::crew::working().to_owned(),
        Standing::Works => match (member.doing(), member.said()) {
            (Some((label, _)), _) => step(label),
            (None, Some(said)) => first_words(said),
            (None, None) => say::team::thinking().to_owned(),
        },
        Standing::AsksYou => match member.asks().first().map(|ask| &ask.what) {
            Some(What::Ask(ask)) => say::team::needs_you_for(&ask.what),
            _ => say::crew::asks_you().to_owned(),
        },
        Standing::Waits => waits(member, cast),
        Standing::Done => report(member).unwrap_or_else(|| say::crew::is_done().to_owned()),
        Standing::Failed => {
            let why = member.fault().map(first_words).or_else(|| report(member));
            why.unwrap_or_else(|| say::crew::no_reason().to_owned())
        }
        Standing::Stopped => say::crew::was_stopped().to_owned(),
        Standing::Left => say::crew::no_report().to_owned(),
    }
}

pub(super) fn span(length: TimeDelta) -> String {
    let seconds = length.num_seconds().max(0).unsigned_abs();
    clock(Duration::from_secs(seconds))
}

pub(super) fn tick(length: TimeDelta) -> String {
    figures::length(u64::try_from(length.num_seconds()).unwrap_or(0))
}

pub(super) fn runs(member: &Member) -> Option<String> {
    let rounds = member.rounds();
    (rounds > 1 && !member.is_open()).then(|| say::team::runs(rounds))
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
    say::team::context(tokens(count))
}

pub(super) fn price(dollars: f64) -> String {
    say::team::price(figures::money(dollars))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rank {
    Failed,
    NeedsYou,
    AtWork,
    Waits,
    Left,
    Stopped,
    Done,
}

pub(super) struct Headline {
    pub(super) first: String,
    pub(super) rest: Vec<(Rank, String)>,
}

fn lead_asks(picture: &Picture) -> bool {
    picture.main.standing() == Standing::AsksYou
}

fn agents_that_ask(picture: &Picture) -> usize {
    let asking = picture.each_agent_once().map(Member::standing);
    asking.filter(|it| *it == Standing::AsksYou).count()
}

pub(super) fn somebody_asks(picture: &Picture) -> bool {
    lead_asks(picture) || agents_that_ask(picture) > 0
}

pub(super) fn headline(picture: &Picture) -> Headline {
    let part = |rank: Rank, count: usize, say: fn(usize) -> String| {
        (count > 0).then(|| (rank, say(count)))
    };
    let of = |rank: Rank, standing: Standing, say: fn(usize) -> String| {
        let all = picture.each_agent_once().map(Member::standing);
        part(rank, all.filter(|own| *own == standing).count(), say)
    };
    let done = of(Rank::Done, Standing::Done, say::team::so_many_done);
    let left = of(Rank::Left, Standing::Left, say::team::without_a_report);
    let stopped = part(Rank::Stopped, picture.stopped(), say::team::so_many_stopped);
    let failed = of(Rank::Failed, Standing::Failed, say::team::so_many_failed);
    if picture.is_over() {
        let lead = picture.main.standing();
        let is_broken = failed.is_some() || left.is_some() || lead == Standing::Failed;
        let was_stopped = stopped.is_some() || lead == Standing::Stopped;
        let took = span(picture.took());
        let first = match (is_broken, was_stopped) {
            (true, _) => say::team::ended_in(took),
            (false, true) => say::team::stopped_after(took),
            (false, false) => say::team::all_done_in(took),
        };
        let done = done.filter(|_| is_broken || was_stopped);
        let rest = [failed, left, stopped, done].into_iter().flatten();
        return Headline {
            first,
            rest: rest.collect(),
        };
    }
    let claude = || (Rank::NeedsYou, say::team::claude_needs_you().to_owned());
    let told = [
        lead_asks(picture).then(claude),
        part(
            Rank::NeedsYou,
            agents_that_ask(picture),
            say::team::need_you,
        ),
        part(Rank::AtWork, picture.at_work(), say::team::at_work),
    ];
    let waits = of(Rank::Waits, Standing::Waits, say::team::so_many_wait);
    let over = [failed, left, stopped, done];
    let mut told: Vec<(Rank, String)> = told.into_iter().flatten().collect();
    let first = match (told.is_empty(), &waits) {
        (false, _) => told.remove(0).1,
        (true, Some((_, waits))) => waits.clone(),
        (true, None) => say::team::main_works().to_owned(),
    };
    told.extend(over.into_iter().flatten());
    told.extend(waits.filter(|(_, waits)| *waits != first));
    Headline { first, rest: told }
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

    pub(super) fn most_lines(&self) -> usize {
        match self.is_asked {
            true => team::ASKED_LINES,
            false => team::URGENT_LINES,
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
    let needs_you = say::crew::asks_you;
    match tool {
        _ if what.is_empty() => Urgent::told(needs_you()),
        _ if is_question => Urgent::told(what),
        Some(tool) => {
            let wish = Wish::of_request(tool, what);
            Urgent {
                command: (tool == SHELL_TOOL).then(|| what.to_owned()),
                ..Urgent::told(wish.wants())
            }
        }
        None => Urgent::told(say::team::needs_you_for(what)),
    }
}

fn asked(wish: Urgent) -> Urgent {
    Urgent {
        is_asked: true,
        ..wish
    }
}

pub(super) fn is_led(member: &Member, picture: &Picture) -> bool {
    let leader = picture.who(member.launched_by());
    leader.is_some_and(Member::is_open)
}

fn failure(member: &Member, picture: &Picture) -> Urgent {
    let said = member.fault().map(first_words);
    let cause = said.as_deref().and_then(Cause::told_by);
    let words = cause.map(|cause| told_as(&Trouble::new(cause), picture.at));
    let outer = member.launched_by();
    let next = match (&words, is_led(member, picture)) {
        (_, true) if outer.is_some() => Some(say::team::outer_decides().to_owned()),
        (_, true) => Some(say::team::main_decides().to_owned()),
        (Some(words), false) => Some(words.advice.clone()),
        (None, false) if member.is_main() => None,
        (None, false) => Some(say::team::nobody_starts_again().to_owned()),
    };
    let why = words.map(|words| words.headline).or(said);
    Urgent {
        next: next.filter(|next| !next.is_empty()),
        ..Urgent::told(why.unwrap_or_else(|| say::crew::no_reason().to_owned()))
    }
}

pub(super) fn urgent(member: &Member, picture: &Picture, tool: Option<&str>) -> Option<Urgent> {
    match member.standing() {
        Standing::AsksYou => match member.asks().first().map(|ask| &ask.what) {
            Some(What::Ask(ask)) => Some(asked(wish(tool, &ask.what, ask.is_question))),
            _ => Some(asked(Urgent::told(say::crew::asks_you()))),
        },
        Standing::Failed => Some(failure(member, picture)),
        _ => None,
    }
}

fn lines(text: &str, width: f32) -> usize {
    let row = (width / team::GLYPH.points()).max(8.0);
    (text.chars().count() as f32 / row).ceil() as usize
}

pub(super) fn urgent_lines(member: &Member, picture: &Picture, width: f32) -> usize {
    let told = urgent(member, picture, Some(SHELL_TOOL));
    told.map_or(0, |told| {
        let in_one_row = lines(&told.whole(), width);
        let rows = match &told.command {
            Some(command) if in_one_row > 1 => lines(&told.told, width) + lines(command, width),
            _ => in_one_row,
        };
        rows.clamp(1, told.most_lines())
    })
}

pub(super) fn parties(word: &Word, cast: &Cast) -> (String, Option<String>) {
    let named = |party: &Party| match party {
        Party::You => say::roles::you().to_owned(),
        Party::Main => say::roles::main().to_owned(),
        Party::Member(key) => cast.name(Some(*key)),
        Party::Stranger(name) if name.is_empty() || ade_core::deeds::is_an_id(name) => {
            say::roles::an_agent().to_owned()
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
        (true, WordKind::Fault) => say::crew::no_reason().to_owned(),
        (true, _) => say::crew::is_done().to_owned(),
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
        Answer::Given if ask.is_question => say::team::answered(),
        Answer::Given => say::team::allowed(),
        Answer::Refused => say::team::denied(),
        Answer::Dropped => say::team::not_answered(),
    })
}
