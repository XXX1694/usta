use chrono::{DateTime, TimeDelta, Utc};

use super::{QueueReason, QueueStep, QueuedTask, SendWhy};
use crate::ids::SessionId;
use crate::trouble::{Cause, Limit};

pub const MOST_RESETS: u32 = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueueNews {
    MustWait(QueueReason),
    Begins(SessionId),
    WillNeverBegin,
    IsReady,
    IsNotReady(QueueReason),
    Heard,
    NotHeard,
    Asks(QueueReason),
    Interrupted,
    Answered,
    LimitReached {
        limit: Limit,
        continue_at: DateTime<Utc>,
    },
    ReserveReached {
        continue_at: Option<DateTime<Utc>>,
    },
    WaitsUntil(DateTime<Utc>),
    IsPutAside,
    GoesOn {
        agent_lives: bool,
    },
    TurnEnded {
        has_checks: bool,
        asks_in_words: bool,
    },
    SentBack,
    Passed {
        asks_in_words: bool,
    },
    DidNotPass(String),
    ChecksDidNotRun(String),
    Fell(Cause),
    StoppedBy(QueueReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub task: QueuedTask,
    pub sends: Option<SendWhy>,
    pub pauses: Option<Cause>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a task that is {step:?} cannot take {news:?}")]
pub struct NotNow {
    pub step: QueueStep,
    pub news: QueueNews,
}

fn goes_on_after(cause: &Cause) -> bool {
    matches!(
        cause,
        Cause::Crashed { .. }
            | Cause::Killed { .. }
            | Cause::Cut
            | Cause::ConversationGone
            | Cause::ServerFault
            | Cause::Overloaded
            | Cause::Offline
    )
}

fn is_waited_out(cause: &Cause) -> bool {
    matches!(
        cause,
        Cause::Offline | Cause::ServerFault | Cause::Overloaded
    )
}

fn rests_for(cause: &Cause) -> TimeDelta {
    match cause {
        Cause::Offline => TimeDelta::seconds(30),
        _ => TimeDelta::minutes(5),
    }
}

fn waits_for_a_reset(cause: &Cause) -> bool {
    matches!(cause, Cause::Limit(limit) if QueueReason::of_a_limit(limit).is_some())
}

fn needs_the_person_for_all(cause: &Cause) -> bool {
    cause.needs_an_account() || *cause == Cause::KeyRefused
}

impl QueuedTask {
    fn goes(mut self, step: QueueStep, reason: Option<QueueReason>, at: DateTime<Utc>) -> Self {
        if step != self.step {
            self.changed_at = at;
        }
        if step.is_over() {
            self.ended_at = Some(at);
        }
        if step != QueueStep::Limited {
            self.continue_at = None;
        }
        self.step = step;
        self.reason = reason;
        self
    }

    pub fn meets(&self, news: QueueNews, at: DateTime<Utc>) -> Result<Move, NotNow> {
        use QueueNews as News;
        use QueueStep as Step;

        let task = self.clone();
        let is_in_a_turn = self.step == Step::Working || self.step == Step::Asked;
        let task = match (self.step, news) {
            (Step::Waiting, News::MustWait(why)) if why.may_be_given(Step::Waiting) => {
                task.goes(Step::Waiting, Some(why), at)
            }
            (Step::Waiting, News::Begins(session)) => {
                let mut task = task.goes(Step::Preparing, None, at);
                task.session_id = Some(session);
                task
            }
            (Step::Waiting, News::WillNeverBegin) => {
                task.goes(Step::Skipped, Some(QueueReason::BeforeNotGood), at)
            }
            (Step::Preparing, News::IsReady) => {
                return Ok(task.goes(Step::Starting, None, at).sending(SendWhy::Task));
            }
            (Step::Preparing | Step::Starting, News::IsNotReady(why))
                if why.is_of_the_preparation() =>
            {
                task.goes(Step::Failed, Some(why), at)
            }
            (Step::Starting, News::NotHeard) => {
                task.goes(Step::Failed, Some(QueueReason::NotHeard), at)
            }
            (
                Step::Starting | Step::Working | Step::Asked | Step::Limited | Step::Checking,
                News::Heard,
            ) => {
                let mut task = task.goes(Step::Working, None, at);
                task.started_at = task.started_at.or(Some(at));
                task
            }
            (Step::Starting | Step::Working | Step::Asked, News::Asks(why))
                if why.may_be_given(Step::Asked) =>
            {
                task.goes(Step::Asked, Some(why), at)
            }
            (Step::Working | Step::Asked | Step::Checking, News::Interrupted) => {
                let mut task = task.goes(Step::Asked, Some(QueueReason::Person), at);
                task.changed_at = at;
                task
            }
            (Step::Asked, News::Answered) => {
                let step = match self.started_at {
                    Some(_) => Step::Working,
                    None => Step::Starting,
                };
                task.goes(step, None, at)
            }
            (_, News::LimitReached { limit, continue_at }) if is_in_a_turn => {
                match QueueReason::of_a_limit(&limit) {
                    Some(why) => task.waits_for_the_plan(why, Some(continue_at), at),
                    None => return Ok(self.falls(Cause::Limit(limit), at)),
                }
            }
            (Step::Working, News::ReserveReached { continue_at }) => {
                task.waits_for_the_plan(QueueReason::Reserve, continue_at, at)
            }
            (Step::Starting | Step::Working | Step::Asked | Step::Checking, News::IsPutAside)
                if self.started_at.is_some() && !self.was_interrupted() =>
            {
                let mut task = task.goes(Step::Limited, Some(QueueReason::Paused), at);
                task.stops += 1;
                task
            }
            (Step::Limited, News::WaitsUntil(until)) => {
                let mut task = task;
                task.continue_at = Some(until);
                task
            }
            (Step::Limited, News::GoesOn { agent_lives }) => {
                let step = match agent_lives {
                    true => Step::Working,
                    false => Step::Starting,
                };
                let was_a_fall = matches!(task.reason, Some(QueueReason::Fault(_)));
                let was_put_aside = task.reason == Some(QueueReason::Paused);
                let mut task = task.goes(step, None, at);
                if was_a_fall {
                    return Ok(task.sending(SendWhy::Mend));
                }
                task.resets += u32::from(!was_put_aside);
                return Ok(task.sending(SendWhy::Reset));
            }
            (
                _,
                News::TurnEnded {
                    has_checks,
                    asks_in_words,
                },
            ) if is_in_a_turn => match has_checks {
                true => task.goes(Step::Checking, None, at),
                false => task.ends_well(asks_in_words, at),
            },
            (Step::Checking, News::SentBack) => task.goes(Step::Working, None, at),
            (Step::Checking, News::Passed { asks_in_words }) => task.ends_well(asks_in_words, at),
            (Step::Checking, News::DidNotPass(told)) => {
                task.goes(Step::Failed, Some(QueueReason::Checks(told)), at)
            }
            (Step::Checking, News::ChecksDidNotRun(told)) => {
                task.goes(Step::Failed, Some(QueueReason::ChecksNotRun(told)), at)
            }
            (Step::Starting, News::Fell(Cause::ConversationGone)) => task,
            (Step::Asked, News::Fell(cause))
                if self.was_interrupted() && cause.ended_the_agent() =>
            {
                task.goes(Step::Stopped, Some(QueueReason::Person), at)
            }
            (Step::Starting | Step::Working | Step::Asked, News::Fell(cause))
                if !waits_for_a_reset(&cause) =>
            {
                return Ok(self.falls(cause, at));
            }
            (Step::Checking, News::Fell(cause)) if cause.ended_the_agent() => {
                return Ok(self.falls(cause, at));
            }
            (Step::Limited, News::Fell(cause)) if cause.ended_the_agent() => task,
            (step, News::StoppedBy(why)) if !step.is_over() && why.may_be_given(Step::Stopped) => {
                task.goes(Step::Stopped, Some(why), at)
            }
            (step, news) => return Err(NotNow { step, news }),
        };
        Ok(task.moved())
    }

    fn waits_for_the_plan(
        self,
        why: QueueReason,
        continue_at: Option<DateTime<Utc>>,
        at: DateTime<Utc>,
    ) -> Self {
        if self.resets >= MOST_RESETS {
            return self.goes(QueueStep::Stopped, Some(QueueReason::LimitAgain), at);
        }
        let mut task = self.goes(QueueStep::Limited, Some(why), at);
        task.stops += 1;
        task.continue_at = continue_at;
        task
    }

    fn ends_well(self, asks_in_words: bool, at: DateTime<Utc>) -> Self {
        let why = asks_in_words.then_some(QueueReason::AsksInWords);
        self.goes(QueueStep::Done, why, at)
    }

    fn falls(&self, cause: Cause, at: DateTime<Utc>) -> Move {
        let task = self.clone();
        if needs_the_person_for_all(&cause) {
            let task = task.goes(QueueStep::Asked, Some(QueueReason::SignIn), at);
            return Move {
                pauses: Some(cause),
                ..task.moved()
            };
        }
        if !goes_on_after(&cause) {
            let pauses = (cause == Cause::Billing).then(|| cause.clone());
            let why = QueueReason::Fault(cause);
            return Move {
                pauses,
                ..task.goes(QueueStep::Failed, Some(why), at).moved()
            };
        }
        if self.mended {
            let why = QueueReason::CrashAgain(cause);
            return task.goes(QueueStep::Stopped, Some(why), at).moved();
        }
        if is_waited_out(&cause) {
            let continue_at = Some(at + rests_for(&cause));
            let mut task = task.goes(QueueStep::Limited, Some(QueueReason::Fault(cause)), at);
            (task.mended, task.continue_at) = (true, continue_at);
            return task.moved();
        }
        let step = match cause.ended_the_agent() || self.started_at.is_none() {
            true => QueueStep::Starting,
            false => QueueStep::Working,
        };
        let mut task = task.goes(step, None, at);
        task.mended = true;
        task.sending(SendWhy::Mend)
    }

    fn moved(self) -> Move {
        Move {
            task: self,
            sends: None,
            pauses: None,
        }
    }

    fn sending(self, why: SendWhy) -> Move {
        Move {
            sends: Some(why),
            ..self.moved()
        }
    }
}
