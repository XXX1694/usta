use std::cmp::Ordering;

use ade_core::{AgentStatus, GateStatus, LineOfWork, Request, Stood, TaskSession, Timeline};

use crate::cockpit::Cockpit;
use crate::evidence::Checked;
use crate::tokens::workline as token;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Said,
    NotChecked,
    Passed,
    Fell,
    Now,
    Undone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub sign: Sign,
    pub has_a_commit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tail {
    Parts { done: usize, all: usize },
    Share(f32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub marks: Vec<Mark>,
    pub tail: Option<Tail>,
    pub waits: bool,
}

impl From<Stood> for Sign {
    fn from(stood: Stood) -> Self {
        match stood {
            Stood::Said => Sign::Said,
            Stood::NotChecked => Sign::NotChecked,
            Stood::Passed => Sign::Passed,
            Stood::Fell => Sign::Fell,
        }
    }
}

pub(crate) fn is_at_work(session: &TaskSession) -> bool {
    let is_busy = matches!(
        session.agent_status,
        AgentStatus::Working | AgentStatus::NeedsYou
    );
    is_busy || session.waits_for_subagents || session.gate_status == GateStatus::Running
}

pub(crate) fn sign_of(request: &Request) -> Sign {
    match request.is_undone {
        true => Sign::Undone,
        false => request.stood().into(),
    }
}

pub(crate) fn sign_of_the_last(
    session: &TaskSession,
    request: &Request,
    cockpit: &Cockpit,
) -> Sign {
    if is_at_work(session) {
        return Sign::Now;
    }
    if request.is_undone {
        return Sign::Undone;
    }
    let judged = cockpit.judged(session);
    let pass_is_over = !cockpit.pass_holds(session);
    match Checked::of(session, judged.as_deref(), pass_is_over) {
        Some(Checked::Going) => Sign::Now,
        Some(Checked::Passed) => Sign::Passed,
        Some(Checked::Failed(_)) => Sign::Fell,
        Some(Checked::Unknown) => Sign::NotChecked,
        None => request.stood().into(),
    }
}

fn tail_of(session: &TaskSession, request: &Request) -> Tail {
    let plan = session.task_progress();
    if plan.total == 0 || plan.done >= plan.total {
        let steps = request.steps as f32;
        return Tail::Share(steps / (steps + token::STEPS_AHEAD));
    }
    match plan.total <= token::MOST_PARTS {
        true => Tail::Parts {
            done: plan.done,
            all: plan.total,
        },
        false => Tail::Share((plan.done as f32 + token::HALF_A_STEP) / plan.total as f32),
    }
}

pub(crate) fn waits(session: &TaskSession, cockpit: &Cockpit) -> bool {
    let timeline = cockpit.state().timeline(session.id);
    let is_asked = timeline.and_then(Timeline::awaiting_user).is_some();
    session.agent_status == AgentStatus::NeedsYou || is_at_work(session) && is_asked
}

impl Drawn {
    pub(crate) fn of(session: &TaskSession, line: &LineOfWork, cockpit: &Cockpit) -> Option<Self> {
        let requests = line.requests();
        let last = requests.last()?;
        let ends = requests.len() - 1;
        let marks = requests.iter().enumerate().map(|(at, request)| Mark {
            sign: match at.cmp(&ends) {
                Ordering::Less => sign_of(request),
                _ => sign_of_the_last(session, request, cockpit),
            },
            has_a_commit: request.commit().is_some(),
        });
        let marks: Vec<Mark> = marks.collect();
        let works = marks.last().is_some_and(|mark| mark.sign == Sign::Now);
        Some(Self {
            tail: works.then(|| tail_of(session, last)),
            waits: works && waits(session, cockpit),
            marks,
        })
    }

    pub(crate) fn works(&self) -> bool {
        self.tail.is_some()
    }

    pub(crate) fn last_ones(mut self, most: usize) -> Self {
        let earlier = self.marks.len().saturating_sub(most);
        self.marks.drain(..earlier);
        self
    }
}
