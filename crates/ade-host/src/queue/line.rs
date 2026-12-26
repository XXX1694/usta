use std::collections::{HashMap, HashSet};

use ade_core::{
    AgentStatus, BusEvent, Fact, QueueNews, QueueReason, QueueStep, QueueTaskId, QueuedTask,
    SessionChange, SessionId, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_words::Told;
use chrono::{DateTime, TimeDelta, Utc};

use super::drive::{Drive, Live};
use super::places::Plan;

const QUIET_FOR: TimeDelta = TimeDelta::seconds(3);
const SILENT_FOR: TimeDelta = TimeDelta::minutes(30);
const CIRCLES_STOP_IT: usize = 2;
const KEPT_RESERVE: &str = "Usta paused this work: the plan has come to the part the person keeps \
in reserve. Say nothing and wait. The next message ends the pause: when it says continue, the plan \
was reset, this call is allowed again and the work goes on from here.";
const IN_CIRCLES: &str = "Usta stopped this task: it goes round in circles. Do nothing more, the \
person will look at it.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Halt {
    Reserve(Option<DateTime<Utc>>),
    Circles(String),
}

impl Halt {
    fn words(&self) -> &'static str {
        match self {
            Halt::Reserve(_) => KEPT_RESERVE,
            Halt::Circles(_) => IN_CIRCLES,
        }
    }

    fn news(self) -> QueueNews {
        match self {
            Halt::Reserve(continue_at) => QueueNews::ReserveReached { continue_at },
            Halt::Circles(fact) => QueueNews::StoppedBy(QueueReason::Circles(fact)),
        }
    }
}

#[derive(Default)]
pub(crate) struct Signs {
    at_work: HashSet<ade_core::EventId>,
    circles: Vec<String>,
}

fn is_work(kind: TraceKind) -> bool {
    matches!(
        kind,
        TraceKind::ToolCall
            | TraceKind::FileEdit
            | TraceKind::Command
            | TraceKind::DeviceAction
            | TraceKind::Subagent
    )
}

pub(super) fn is_a_sign(row: &TraceEvent) -> bool {
    is_work(row.kind) || row.fact == Some(Fact::Told(Told::GoesInCircles))
}

impl Signs {
    pub(super) fn learn(all: &mut HashMap<SessionId, Self>, row: &TraceEvent) {
        let signs = all.entry(row.session_id).or_default();
        if !is_work(row.kind) {
            if let TracePayload::Text { text } = &row.payload {
                signs.circles.push(text.clone());
            }
        } else if row.is_running() {
            signs.at_work.insert(row.id);
        } else {
            signs.at_work.remove(&row.id);
        }
    }
}

impl Drive {
    fn why_it_halts(
        &self,
        task: &QueuedTask,
        session: SessionId,
        now: DateTime<Utc>,
    ) -> Option<Halt> {
        let signs = self.signs.get(&session);
        let circles = signs.map(|signs| signs.circles.as_slice());
        let circles = circles.unwrap_or_default();
        if circles.len() >= CIRCLES_STOP_IT {
            return circles.last().cloned().map(Halt::Circles);
        }
        let (busy, copies) = (HashSet::new(), HashMap::new());
        match self.ground(&busy, &copies, None, now).plan_for(task) {
            Plan::IsKept(continue_at) => Some(Halt::Reserve(continue_at)),
            Plan::Allows | Plan::IsNotKnown => None,
        }
    }

    fn is_silent(
        &self,
        task: &QueuedTask,
        live: &Live,
        session: &TaskSession,
        now: DateTime<Utc>,
    ) -> bool {
        let signs = self.signs.get(&session.id);
        let has_a_tool = signs.is_some_and(|signs| !signs.at_work.is_empty());
        let is_in_a_turn = session.agent_status == AgentStatus::Working;
        let is_at_work = has_a_tool || !is_in_a_turn && session.commands_left_running > 0;
        let heard = session.heard_at.max(live.heard);
        let began = live.since.max(task.changed_at);
        let last = heard.map_or(began, |heard| heard.max(began));
        !is_at_work && now - last >= SILENT_FOR
    }

    pub(super) fn has_been_halted(&self, id: QueueTaskId) -> bool {
        let live = self.live.get(&id).filter(|live| live.halt.is_some());
        live.is_some_and(|live| self.grounds.halts.stopped_at(live.session).is_some())
    }

    pub(super) async fn holds_the_line(&mut self, id: QueueTaskId, now: DateTime<Utc>) {
        let task = self.task(id).filter(|task| task.step == QueueStep::Working);
        let (Some(task), Some(live)) = (task.cloned(), self.live.get(&id)) else {
            return;
        };
        let Some(session) = self.sessions.get(&live.session).cloned() else {
            return;
        };
        if self.is_silent(&task, live, &session, now) {
            self.is_stopped(id, QueueReason::Silent).await;
            return;
        }
        let why = self.why_it_halts(&task, session.id, now);
        let halts = self.grounds.halts.clone();
        let Some(live) = self.live.get_mut(&id) else {
            return;
        };
        if !halts.holds(session.id) {
            live.halt = None;
        }
        let is_for_the_reserve = matches!(live.halt, Some(Halt::Reserve(_)));
        let has_stopped = halts.stopped_at(session.id).is_some();
        match why {
            Some(why) if live.halt.is_none() => {
                halts.stops(session.id, why.words());
                live.halt = Some(why);
            }
            None if is_for_the_reserve && !has_stopped => {
                halts.lets_go_on(session.id);
                live.halt = None;
            }
            _ => {}
        }
        let Some(stopped) = halts.stopped_at(session.id) else {
            return;
        };
        let last = session.heard_at.map_or(stopped, |heard| heard.max(stopped));
        let is_over = session.agent_status != AgentStatus::Working || now - last >= QUIET_FOR;
        if is_over && let Some(why) = live.halt.take() {
            self.rests_at_the_line(id, &session, why).await;
        }
    }

    async fn rests_at_the_line(&mut self, id: QueueTaskId, session: &TaskSession, why: Halt) {
        let is_left = matches!(why, Halt::Circles(_));
        if self.moves(id, why.news()).await.is_none() {
            return;
        }
        if is_left {
            self.settles(session.id, None);
            return;
        }
        self.comes_to_rest(session.id, Told::PlanLimit);
    }

    pub(super) fn changes(&mut self, session: SessionId, change: &SessionChange) {
        let known = self.sessions.get(&session);
        if let Some(changed) = known.and_then(|known| change.on(known)) {
            let changed = std::sync::Arc::new(changed);
            self.desk
                .bus
                .publish(BusEvent::Session(std::sync::Arc::clone(&changed)));
            self.sessions.insert(session, changed);
        }
    }
}
