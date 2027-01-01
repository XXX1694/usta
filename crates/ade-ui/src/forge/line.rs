use ade_core::Lack;
use ade_core::forge::{Followed, Kind, Pr, PrId, Proven, Repo, Stands};
use ade_words as say;
use chrono::{DateTime, Utc};

use super::server_name;
use super::sign::PrSign;
use crate::trouble::reset_time;

const GH: &str = "gh";
const GLAB: &str = "glab";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrStep {
    SeeWhatFailed,
    GiveTheLog { rests: bool },
    GiveTheComments(usize),
    SeeConflicts,
    RunAgain,
    SeeComments,
    Merge { rests: bool },
    Get,
    EndSession,
    StopFixing,
    SignIn,
    SignInAgain,
    OpenPage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrOther {
    OpenPage,
    AskToResolve,
    RunAgain,
    MergeAnyway,
    DeleteTheBranch,
    CloseTheIssue,
    WriteToTheIssue,
    StopFixing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrLine {
    pub(crate) id: PrId,
    pub(crate) sign: Option<PrSign>,
    pub(crate) line: String,
    pub(crate) under: Option<String>,
    pub(crate) as_of: Option<String>,
    pub(crate) step: Option<PrStep>,
    pub(crate) others: Vec<PrOther>,
    pub(crate) head: Option<String>,
    pub(crate) is_over: bool,
}

type Told = (Option<PrSign>, String, Option<PrStep>);

pub(crate) fn name_of(id: &PrId) -> String {
    match id.repo.kind {
        Kind::GitHub => say::pr::name(id.number),
        Kind::GitLab => say::pr::name_on_gitlab(id.number),
    }
}

fn ready(name: &str, proven: Proven) -> (PrSign, String) {
    match proven {
        Proven::All => (PrSign::Passed, say::pr::all_passed(name)),
        Proven::Nothing => (PrSign::Ended, say::pr::no_checks(name)),
        Proven::Cancelled { passed, cancelled } => (
            PrSign::Ended,
            say::pr::some_cancelled(name, passed, cancelled),
        ),
        Proven::Partly { passed, all } => (PrSign::Ended, say::pr::some_passed(name, passed, all)),
    }
}

fn told(pr: &Pr, name: &str) -> Told {
    let server = pr.id.repo.kind.name();
    let needs_you = |line: String, step| (Some(PrSign::NeedsYou), line, Some(step));
    let goes = |line: String, step| (Some(PrSign::Goes), line, step);
    let rests = Some(PrStep::Merge { rests: true });
    match pr.stands() {
        Stands::Merged => (
            Some(PrSign::Passed),
            say::pr::merged(name),
            Some(PrStep::EndSession),
        ),
        Stands::Closed => (Some(PrSign::NothingToFix), say::pr::closed(name), None),
        Stands::Queued => goes(say::pr::in_the_queue(name), None),
        Stands::Conflicts => needs_you(say::pr::conflicts(name, &pr.base), PrStep::SeeConflicts),
        Stands::Failed(checks) => {
            let line = match checks.as_slice() {
                [check] => say::pr::one_failed(name, check),
                many => say::pr::failed(name, many.len()),
            };
            needs_you(line, PrStep::SeeWhatFailed)
        }
        Stands::NotRun(checks) => {
            let line = match checks.as_slice() {
                [check] => say::pr::one_not_run(name, server, check),
                many => say::pr::not_run(name, server, many.len()),
            };
            (Some(PrSign::NothingToFix), line, Some(PrStep::RunAgain))
        }
        Stands::ChangesAsked(people) => {
            let line = match people.as_slice() {
                [who] => say::pr::one_asks_for_changes(name, who),
                _ => say::pr::changes_asked(name),
            };
            needs_you(line, PrStep::SeeComments)
        }
        Stands::Checking { done, all } => goes(say::pr::checks_going(name, done, all), rests),
        Stands::NotSaidYet => goes(say::pr::not_said_yet(name, server), rests),
        Stands::Draft => goes(say::pr::draft(name), None),
        Stands::Behind => goes(say::pr::behind(name, &pr.base), Some(PrStep::Get)),
        Stands::AwaitsReview => goes(say::pr::waits_for_review(name), None),
        Stands::Held => goes(say::pr::held(name, server), None),
        Stands::Ready { proven, may_merge } => {
            let (sign, line) = ready(name, proven);
            let step = may_merge.then_some(PrStep::Merge { rests: false });
            (Some(sign), line, step)
        }
    }
}

fn under(pr: &Pr) -> Option<String> {
    let nothing = say::pr::nothing_to_fix().to_owned();
    matches!(pr.stands(), Stands::NotRun(_)).then_some(nothing)
}

fn missing(lack: &Lack, repo: &Repo, now: DateTime<Utc>) -> (Option<String>, Option<PrStep>) {
    let server = &server_name(repo);
    let program = match repo.kind {
        Kind::GitHub => GH,
        Kind::GitLab => GLAB,
    };
    let page = Some(PrStep::OpenPage);
    match lack {
        Lack::NoProgram => (None, page),
        Lack::NoSignIn => (Some(say::pr::not_signed_in(server)), Some(PrStep::SignIn)),
        Lack::SignInExpired => (
            Some(say::pr::sign_in_expired(server)),
            Some(PrStep::SignInAgain),
        ),
        Lack::NotSeen { account } => {
            let who = account.as_ref().map(say::pr::not_seen_by);
            let words = who.unwrap_or_else(|| say::pr::not_seen().to_owned());
            (Some(words), page)
        }
        Lack::TooOld(_) => (Some(say::pr::too_old(program)), page),
        Lack::Limited { until: Some(until) } => {
            let until = reset_time(*until, now);
            (Some(say::pr::wait_until(server, until)), None)
        }
        Lack::Limited { until: None } => (Some(say::pr::wait(server)), None),
        Lack::Offline => (Some(say::pr::no_connection(server)), None),
        _ => (Some(say::pr::no_answer(server)), None),
    }
}

fn keeps_the_last_sight(lack: &Lack) -> bool {
    matches!(
        lack,
        Lack::Offline | Lack::TimedOut | Lack::Said(_) | Lack::Limited { .. } | Lack::NotRunning
    )
}

fn at_rest(step: PrStep) -> Option<PrStep> {
    match step {
        PrStep::Merge { .. } => Some(PrStep::Merge { rests: true }),
        PrStep::RunAgain | PrStep::Get => None,
        other => Some(other),
    }
}

impl PrLine {
    pub(crate) fn of(followed: &Followed, now: DateTime<Utc>) -> Option<Self> {
        let id = followed.id()?;
        let name = name_of(&id);
        let seen = followed.seen.as_ref();
        let lack = followed.lack.as_ref();
        let known = seen.filter(|pr| pr.is_over() || lack.is_none_or(keeps_the_last_sight));
        let lack = lack.filter(|_| known.is_none_or(|pr| !pr.is_over()));
        let missing = lack.map(|lack| missing(lack, &id.repo, now));
        let (sign, line, step) = match known {
            Some(pr) => told(pr, &name),
            None => (None, say::pr::is_open(&name), None),
        };
        let conflicts = known.is_some_and(|pr| pr.stands() == Stands::Conflicts);
        let is_dim = lack.is_some() && known.is_some();
        let as_of = followed.read_at.filter(|_| is_dim);
        let (under, step) = match missing {
            Some((under, instead)) => (under, instead.or(step.and_then(at_rest))),
            None => (known.and_then(under), step),
        };
        let page = (step != Some(PrStep::OpenPage)).then_some(PrOther::OpenPage);
        let asks = (conflicts && !is_dim).then_some(PrOther::AskToResolve);
        Some(Self {
            sign,
            line,
            under,
            as_of: as_of.map(|at| say::pr::as_of(reset_time(at, now))),
            step,
            others: asks.into_iter().chain(page).collect(),
            head: known.map(|pr| pr.head.clone()),
            is_over: known.is_some_and(Pr::is_over),
            id,
        })
    }

    pub(crate) fn is_merged(&self) -> bool {
        self.is_over && self.sign == Some(PrSign::Passed)
    }

    pub(crate) fn is_dim(&self) -> bool {
        self.as_of.is_some()
    }

    pub(crate) fn is_about(&self, head: Option<&str>) -> bool {
        let same = self.head.as_deref().zip(head);
        !self.is_over || same.is_some_and(|(there, here)| there.starts_with(here))
    }
}

#[cfg(test)]
mod tests;
