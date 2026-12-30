use ade_core::{
    AgentStatus, GateStatus, LineOfWork, Request, SessionId, Stood, TaskSession, Timeline,
};

use crate::cockpit::Cockpit;
use crate::evidence::Checked;
use crate::signal::{Around, came_of_the_turn};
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
    pub session: SessionId,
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
    if is_at_work(session) || cockpit.asks_at_rest(session.id) {
        return Sign::Now;
    }
    let around = Around::of(session, cockpit);
    if around.awaits_its_proof {
        return Sign::Now;
    }
    if request.is_undone {
        return Sign::Undone;
    }
    match came_of_the_turn(session, &around) {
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
    let asks = session.agent_status == AgentStatus::NeedsYou || cockpit.asks_at_rest(session.id);
    asks || is_at_work(session) && is_asked
}

impl Drawn {
    pub(crate) fn of(session: &TaskSession, line: &LineOfWork, cockpit: &Cockpit) -> Option<Self> {
        Self::of_these(session, line.requests(), cockpit)
    }

    pub(crate) fn on_home(
        session: &TaskSession,
        line: &LineOfWork,
        cockpit: &Cockpit,
    ) -> Option<Self> {
        let requests = line.requests();
        let earlier = requests.len().saturating_sub(token::ON_HOME);
        let mut drawn = Self::of_these(session, &requests[earlier..], cockpit)?;
        if let Some(Tail::Share(share)) = &mut drawn.tail {
            *share = (*share * token::PARTS_ON_HOME).floor() / token::PARTS_ON_HOME;
        }
        Some(drawn)
    }

    fn of_these(session: &TaskSession, requests: &[Request], cockpit: &Cockpit) -> Option<Self> {
        let (last, earlier) = requests.split_last()?;
        let mark = |request: &Request, sign| Mark {
            sign,
            has_a_commit: request.has_a_commit(),
        };
        let marks = earlier
            .iter()
            .map(|request| mark(request, sign_of(request)));
        let now = mark(last, sign_of_the_last(session, last, cockpit));
        let marks: Vec<Mark> = marks.chain([now]).collect();
        let works = marks.last().is_some_and(|mark| mark.sign == Sign::Now);
        Some(Self {
            session: session.id,
            tail: works.then(|| tail_of(session, last)),
            waits: works && waits(session, cockpit),
            marks,
        })
    }

    pub(crate) fn works(&self) -> bool {
        self.tail.is_some()
    }
}
