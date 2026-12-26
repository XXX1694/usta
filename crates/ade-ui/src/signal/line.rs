use ade_core::{
    AgentStatus, Cause, Doing, Fact, GateStatus, Limit, TaskProgress, TaskSession, Toil,
    WhichChecks,
};
use ade_words::{self as say, Told, figures};
use chrono::{DateTime, TimeDelta, Utc};

use super::{Around, Files};
use crate::cockpit::Awaited;
use crate::evidence::{Checked, Judged, parted};
use crate::trouble::{self, comes_at, reset_time};

const LONG: TimeDelta = TimeDelta::seconds(60);
const TESTS: [&str; 2] = ["test", "tests"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Works(Toil),
    WaitsForAgents,
    Silent,
    Starts,
    GoesThere,
    NeedsYou,
    Failed,
    Paused,
    Ready,
    Answered,
    NotStarted,
    Stopped,
    Ended,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub sign: Sign,
    pub text: Option<String>,
    pub lasts: Option<String>,
    pub shorter: Option<String>,
    pub proof: Option<String>,
    pub steps: Option<TaskProgress>,
}

impl Line {
    pub fn fitted(&self, fits: impl Fn(&str) -> bool) -> Option<String> {
        let ways = [self.said(), self.shorter.clone()];
        let mut ways = ways.into_iter().flatten();
        ways.find(|way| fits(way)).or_else(|| {
            let whole = self.shorter.as_ref().or(self.text.as_ref());
            whole.cloned()
        })
    }

    pub fn said(&self) -> Option<String> {
        let text = self.text.as_deref()?;
        Some(match &self.lasts {
            Some(lasts) => say::signal::lasting(text, lasts),
            None => text.to_owned(),
        })
    }
}

impl Sign {
    pub fn needs_me(self) -> bool {
        matches!(self, Self::NeedsYou | Self::Failed)
    }

    pub fn works(self) -> bool {
        matches!(
            self,
            Self::Works(_) | Self::WaitsForAgents | Self::Silent | Self::Starts | Self::GoesThere
        )
    }
}

fn told(sign: Sign, text: impl Into<String>) -> (Sign, String) {
    (sign, text.into())
}

fn minutes(lasts: TimeDelta) -> String {
    figures::left(u64::try_from(lasts.num_seconds()).unwrap_or(0) / 60 * 60)
}

fn held_up(session: &TaskSession, now: DateTime<Utc>) -> Option<(Sign, String)> {
    let is_held = matches!(
        session.agent_status,
        AgentStatus::NeedsYou | AgentStatus::Failed
    );
    let trouble = session.trouble.as_ref().filter(|_| is_held)?;
    Some(match (&trouble.cause, trouble.resets_at) {
        (Cause::Cut, _) => told(Sign::NeedsYou, say::signal::cut_off()),
        (Cause::Crashed { .. }, _) => told(Sign::Failed, say::signal::closed_with_an_error()),
        (Cause::Limit(_), _) if trouble.is_over_at(now) => {
            told(Sign::NeedsYou, say::signal::limit_is_back())
        }
        (Cause::Limit(limit), Some(at)) => {
            let words = match limit {
                Limit::Model(model) => {
                    say::signal::limit_of_a_model_until(model, comes_at(at, now))
                }
                _ => say::signal::limit_until(comes_at(at, now)),
            };
            match session.waits_for_time(now) {
                true => told(
                    Sign::Paused,
                    say::signal::waits_for_the_limit(reset_time(at, now)),
                ),
                false => told(Sign::NeedsYou, words),
            }
        }
        _ => told(
            Sign::NeedsYou,
            trouble::line(session, now).unwrap_or_default(),
        ),
    })
}

fn shorter(
    session: &TaskSession,
    (sign, around): (Sign, &Around),
    now: DateTime<Utc>,
) -> Option<String> {
    match sign {
        Sign::WaitsForAgents => around.awaited.as_ref().map(Awaited::in_a_number),
        Sign::Paused => {
            let trouble = session.trouble.as_ref()?;
            let at = comes_at(trouble.resets_at?, now);
            Some(say::signal::limit_until(at))
        }
        _ => None,
    }
}

fn is_tests(name: &str) -> bool {
    TESTS.contains(&name)
}

fn which(names: &[String]) -> WhichChecks {
    match names {
        [one] if is_tests(one) => WhichChecks::Tests,
        [one] => WhichChecks::One(one.clone()),
        _ => WhichChecks::Several,
    }
}

fn failed(which: &WhichChecks) -> String {
    match which {
        WhichChecks::Tests => say::signal::tests_failed().to_owned(),
        WhichChecks::One(name) => say::signal::check_failed(name),
        WhichChecks::Several => say::signal::checks_failed().to_owned(),
    }
}

fn passed(which: &WhichChecks) -> String {
    match which {
        WhichChecks::Tests => say::signal::ready_tests_passed().to_owned(),
        WhichChecks::One(name) => say::signal::ready_check_passed(name),
        WhichChecks::Several => say::signal::ready_checks_passed().to_owned(),
    }
}

fn fell(judged: &Judged) -> String {
    match &judged.fell {
        Some(which) => failed(which),
        None => parted(&judged.evidence.line).0,
    }
}

fn judged(around: &Around) -> Option<&Judged> {
    let is_about_this = around.holds_its_work || around.is_proven_anew;
    let is_about_this = is_about_this || around.turn.files != Files::Untouched;
    around.judged.as_deref().filter(|_| is_about_this)
}

fn checked(session: &TaskSession, around: &Around) -> Option<Checked> {
    let judged = judged(around);
    let checked = Checked::of(session, judged, around.pass_is_over);
    let touched_nothing = around.turn.files == Files::Untouched && !around.holds_its_work;
    checked.filter(|checked| {
        let says_nothing = *checked == Checked::Unknown && judged.is_none();
        !(says_nothing && touched_nothing)
    })
}

fn that_passed(around: &Around) -> WhichChecks {
    let hold = judged(around).and_then(|judged| judged.hold.clone());
    hold.unwrap_or_else(|| which(&around.turn.passed))
}

fn proof(session: &TaskSession, around: &Around) -> Option<String> {
    let turn = &around.turn;
    let steps = session.steps_now().unwrap_or_default();
    let left = steps.total.saturating_sub(steps.done);
    if left > 0 {
        return Some(say::home::steps_left(left));
    }
    let checked = checked(session, around);
    if checked == Some(Checked::Passed) && around.is_unsent {
        return Some(say::home::not_sent().to_owned());
    }
    if checked == Some(Checked::Passed) {
        return Some(match that_passed(around) {
            WhichChecks::Tests => say::home::tests_passed().to_owned(),
            WhichChecks::One(name) => say::home::check_passed(name),
            WhichChecks::Several => say::home::checks_passed().to_owned(),
        });
    }
    let has_changed = around.holds_its_work || turn.files == Files::Edited;
    let has_changed = has_changed || checked == Some(Checked::Unknown);
    has_changed.then(|| say::home::not_checked().to_owned())
}

fn asks(session: &TaskSession, around: &Around) -> String {
    let asked = session.asking();
    let is_there = |known: Told| asked.as_ref().is_some_and(|fact| fact.is(&known));
    if is_there(Told::PlanReady) {
        return say::signal::plan_ready().to_owned();
    }
    if around.asks_in_the_terminal || is_there(Told::WaitsInTheTerminal) {
        return say::signal::answer_in_the_terminal().to_owned();
    }
    if let Some(Fact::Wants(wish)) = &asked {
        return wish.wants();
    }
    let said = session.attention_said();
    said.unwrap_or_else(|| say::signal::wait_for_you().to_owned())
}

fn step_of(doing: &Doing, around: &Around) -> String {
    match &doing.act {
        Fact::Told(Told::Checking { name }) if around.approved.len() > 1 => {
            let at = around.approved.iter().position(|check| check == name);
            let named = match is_tests(name) {
                true => say::signal::tests(),
                false => name,
            };
            match at {
                Some(at) => say::signal::checking_one_of(named, at + 1, around.approved.len()),
                None => doing.act.say(),
            }
        }
        act => act.say(),
    }
}

type Works = ((Sign, String), Option<String>);

fn works(session: &TaskSession, around: &Around, now: DateTime<Utc>) -> Works {
    if let Some(awaited) = &around.awaited {
        return (told(Sign::WaitsForAgents, awaited.in_a_list()), None);
    }
    if let Some(silence) = session.silent_for(now) {
        return (
            told(Sign::Silent, say::signal::silent(minutes(silence))),
            None,
        );
    }
    let Some(doing) = session.doing() else {
        return (
            told(Sign::Works(Toil::Thinks), say::signal::thinking()),
            None,
        );
    };
    if doing.act.is(&Told::Working) {
        return (
            told(Sign::Works(Toil::Thinks), say::signal::thinking()),
            None,
        );
    }
    let step = step_of(&doing, around);
    let lasts = doing.lasts(now);
    let is_long = lasts >= LONG && !doing.act.is(&Told::Thinking);
    let lasts = is_long.then(|| minutes(lasts));
    (told(Sign::Works(doing.toil()), step), lasts)
}

pub(super) fn asks_you(session: &TaskSession, around: &Around) -> bool {
    let is_told_done = checked(session, around) == Some(Checked::Passed);
    let has_edited = around.turn.files == Files::Edited;
    around.turn.ends_with_a_question && !(has_edited && is_told_done)
}

fn rests(session: &TaskSession, around: &Around) -> (Sign, String) {
    if around.queued > 0 {
        return told(Sign::Paused, say::signal::message_waits());
    }
    if session.was_interrupted() {
        return told(Sign::Stopped, say::signal::you_stopped_it());
    }
    let was_asked = !session.prompt.is_empty() || session.turn_started_at.is_some();
    let is_for_review = session.rests_as() == AgentStatus::ReadyForReview;
    if !was_asked && !is_for_review {
        return told(Sign::NotStarted, say::signal::not_started());
    }
    let judged = judged(around);
    if let Some(judged) = judged.filter(|judged| judged.has_fallen()) {
        return told(Sign::Failed, fell(judged));
    }
    if asks_you(session, around) {
        return told(Sign::NeedsYou, say::signal::asks_you());
    }
    let steps = session.steps_now().unwrap_or_default();
    let left = steps.total.saturating_sub(steps.done);
    let turn = &around.turn;
    let has_changed = match turn.files {
        _ if around.holds_its_work => true,
        Files::Edited => true,
        Files::Untouched => false,
        Files::Unknown => is_for_review,
    };
    match left {
        0 => {}
        left if has_changed => return told(Sign::Ready, say::home::steps_left(left)),
        left => return told(Sign::Answered, say::signal::answered_steps_left(left)),
    }
    let touched_nothing = turn.files == Files::Untouched && !around.holds_its_work;
    let was_left_unchecked = around.holds_its_work || turn.files == Files::Edited;
    let is_sure = around.is_clean || !turn.has_run_something;
    let was_checked_before = touched_nothing && turn.passed.is_empty() && judged.is_none();
    match checked(session, around) {
        Some(Checked::Passed) if around.is_unsent => {
            told(Sign::Ready, say::signal::ready_not_sent())
        }
        Some(Checked::Passed) if !was_checked_before => {
            told(Sign::Ready, passed(&that_passed(around)))
        }
        Some(Checked::Unknown) => told(Sign::Ready, say::signal::finished_not_checked()),
        _ if was_left_unchecked => told(Sign::Ready, say::signal::finished_not_checked()),
        _ if touched_nothing && is_sure => told(Sign::Answered, say::signal::answered()),
        _ if is_for_review => told(Sign::Ready, say::signal::finished()),
        _ => told(Sign::Answered, say::signal::finished()),
    }
}

pub fn line(session: &TaskSession, around: &Around, now: DateTime<Utc>) -> Line {
    let steps = session.steps_now().filter(|steps| steps.total > 0);
    let silent = |sign| Line {
        sign,
        text: None,
        lasts: None,
        shorter: None,
        proof: None,
        steps: None,
    };
    let status = session.agent_status;
    let is_asked = status == AgentStatus::NeedsYou;
    let checks_failed = session.is_active() && session.gate_status == GateStatus::Failed;
    let mut lasts = None;
    let (sign, text) = if around.starts && !session.main_agent_works() && !is_asked {
        told(Sign::Starts, say::signal::starting())
    } else if let Some(held) = held_up(session, now) {
        held
    } else if status == AgentStatus::GateFailed {
        told(Sign::Failed, failed(&which(&around.turn.failed)))
    } else if status == AgentStatus::Failed {
        told(Sign::Failed, say::signal::closed_with_an_error())
    } else if is_asked {
        told(Sign::NeedsYou, asks(session, around))
    } else if status == AgentStatus::Working {
        let (told, since) = works(session, around, now);
        lasts = since;
        told
    } else if checks_failed {
        told(Sign::Failed, failed(&which(&around.turn.failed)))
    } else if !around.is_open {
        return silent(Sign::Ended);
    } else if let Some((mood, words)) = &around.pr {
        told(mood.sign(), words)
    } else if !session.talks_in_the_chat() && status != AgentStatus::ReadyForReview {
        return silent(Sign::NotStarted);
    } else if around.awaits_its_proof {
        told(Sign::Works(Toil::Thinks), say::signal::thinking())
    } else {
        rests(session, around)
    };
    let tells_steps = match sign {
        Sign::Paused => session.trouble.is_some(),
        Sign::Stopped => true,
        Sign::GoesThere => false,
        sign => sign.works(),
    };
    let has_rested = matches!(sign, Sign::Ready | Sign::Answered) && around.pr.is_none();
    Line {
        sign,
        text: Some(text),
        lasts,
        shorter: shorter(session, (sign, around), now),
        proof: proof(session, around).filter(|_| has_rested),
        steps: steps.filter(|_| tells_steps),
    }
}

#[cfg(test)]
mod tests;
