use ade_core::{
    AgentKind, Project, SessionId, TaskProgress, TaskSession, TaskState, VariantGroupId,
};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::{Pixels, SharedString};

use super::entry::Entry;
use super::keys::Acts;
use super::line::{waits_said, when};
use crate::cockpit::HomeKey;
use crate::signal::{self, Sign, changed};
use crate::tokens::{home, space};
use crate::workline::Drawn;

const MOST_SEGMENTS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Compare(VariantGroupId),
    Review,
    Send,
    Chat(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Steps {
    pub(super) all: TaskProgress,
    pub(super) are_drawn: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hand {
    pub(super) is_here: bool,
    pub(super) acts: Acts,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shown {
    pub(super) id: SessionId,
    pub(super) agent: AgentKind,
    pub(super) section: HomeKey,
    pub(super) sign: Sign,
    pub(super) is_seen: bool,
    pub(super) name: SharedString,
    pub(super) place: Option<(SharedString, Option<String>)>,
    pub(super) waits: Option<SharedString>,
    pub(super) text: Option<SharedString>,
    pub(super) spoken: SharedString,
    pub(super) steps: Option<Steps>,
    pub(super) work: Option<Drawn>,
    pub(super) changed: Option<SharedString>,
    pub(super) way: Option<Way>,
    pub(super) age: SharedString,
    pub(super) hand: Hand,
}

impl Shown {
    pub(super) fn of(
        entry: &Entry,
        (name, place): (&SharedString, Option<&Project>),
        asks: Option<SharedString>,
        hand: Hand,
        now: DateTime<Utc>,
    ) -> Self {
        let session = &entry.session;
        let waits = entry.section == HomeKey::NeedsYou;
        Self {
            id: session.id,
            agent: session.agent,
            section: entry.section,
            sign: entry.line.sign,
            is_seen: !session.has_news(),
            name: name.clone(),
            place: place.map(|place| (place.name.clone().into(), place.stack.clone())),
            waits: waits.then(|| waits_said(session, now)),
            text: asks.or_else(|| text_of(entry).map(SharedString::from)),
            spoken: spoken(entry),
            steps: steps_of(entry),
            work: entry.work.clone(),
            changed: changed_of(entry),
            way: way_of(entry),
            age: when(session, now),
            hand,
        }
    }
}

fn step_now(session: &TaskSession) -> Option<String> {
    session.steps_now()?;
    let is = |state: TaskState| session.tasks.iter().find(move |task| task.state == state);
    let step = is(TaskState::InProgress).or_else(|| is(TaskState::Pending))?;
    Some(step.title.clone())
}

pub(super) fn text_of(entry: &Entry) -> Option<String> {
    let line = &entry.line;
    match entry.section {
        HomeKey::Working if matches!(line.sign, Sign::Silent | Sign::GoesThere) => {
            line.text.clone()
        }
        HomeKey::Working => step_now(&entry.session)
            .or_else(|| entry.asked.clone())
            .or_else(|| line.text.clone()),
        HomeKey::Review | HomeKey::Away if line.sign == Sign::Ready => {
            line.proof.clone().or_else(|| line.said())
        }
        _ => line.said(),
    }
}

fn spoken(entry: &Entry) -> SharedString {
    let session = &entry.session;
    let whole = signal::spoken(session, &entry.line).to_string();
    let steps = session.steps_now().unwrap_or_default();
    let is_told_by_step = entry.section == HomeKey::Working && steps.total > 0;
    let told = match text_of(entry).filter(|_| is_told_by_step) {
        Some(text) => {
            let at = (steps.done + 1).min(steps.total);
            let step = say::home::spoken_step(at, steps.total);
            let working = say::signal::spoken_working();
            [session.shown_title(), working, &step, &text].join(", ")
        }
        None => whole,
    };
    let diff = session.diff;
    let lines = say::home::spoken_lines(diff.added, diff.removed);
    match entry.has_its_change {
        false => told.into(),
        true => [told, lines].join(", ").into(),
    }
}

pub(super) fn segment_width(steps: TaskProgress) -> Pixels {
    let share = (home::SEGMENTS + space::S1) / steps.total.max(1) as f32 - space::S1;
    share.min(home::SEGMENT.px())
}

fn steps_of(entry: &Entry) -> Option<Steps> {
    let steps = entry.session.steps_now().filter(|steps| steps.total > 0);
    let all = steps.filter(|_| entry.section == HomeKey::Working)?;
    Some(Steps {
        all,
        are_drawn: all.total <= MOST_SEGMENTS,
    })
}

fn changed_of(entry: &Entry) -> Option<SharedString> {
    let is_told = entry.section != HomeKey::NeedsYou;
    let told = changed(entry.session.diff).filter(|_| is_told && entry.has_its_change);
    told.map(SharedString::from)
}

fn way_of(entry: &Entry) -> Option<Way> {
    if let Some(group) = entry.compares {
        return Some(Way::Compare(group));
    }
    match entry.section {
        HomeKey::Review | HomeKey::Away if entry.waits_to_be_sent() => Some(Way::Send),
        HomeKey::Review | HomeKey::Away if entry.can_be_reviewed() => Some(Way::Review),
        HomeKey::NeedsYou | HomeKey::Away if entry.line.sign != Sign::Ready => {
            Some(Way::Chat(entry.way()))
        }
        _ => None,
    }
}
