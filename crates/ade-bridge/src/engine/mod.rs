mod asks;
mod crew;
mod events;
mod forget;
mod gates;
mod handover;
mod messages;
mod questions;
mod running;
mod tools;
mod transcript;
mod turn;

use std::collections::HashMap;
use std::time::{Duration, Instant};

use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, EventBus, ModelChoice, PermissionMode,
    SessionId, Stage, TaskSession, TraceEvent, TraceKind,
};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::agent::Agent;
use crate::event::{Common, HookKind};
use crate::server::Incoming;
use crate::transcript::Tail;

use asks::Ask;
use crew::Crew;
use gates::GateRun;
use messages::Streaming;
use running::Tools;
use turn::{Compaction, Turn};

pub(crate) use gates::{Checks, Step};

const AGENT: &str = "claude";
const MODE_GRACE: Duration = Duration::from_millis(300);
const HEARD_EVERY_MS: i64 = 30_000;
const ROUND: Duration = Duration::from_secs(30);

pub(crate) struct Live {
    session: TaskSession,
    crew: Crew,
    turn: Turn,
    compaction: Option<Compaction>,
    stirred: Instant,
    tools: Tools,
    message: Option<Streaming>,
    closed: Option<Streaming>,
    asks: Vec<Ask>,
    touched: Vec<String>,
    task_ids: HashMap<String, String>,
    tail: Option<Tail>,
    window: Option<u64>,
    streamed: bool,
    status_seen: bool,
    said: Option<String>,
    asked_mode: Option<PermissionMode>,
    asked_at: Option<Instant>,
    gate: Option<GateRun>,
    gate_tries: u32,
}

impl Live {
    fn new(session: TaskSession) -> Self {
        Self {
            session,
            crew: Crew::default(),
            turn: Turn::default(),
            compaction: None,
            stirred: Instant::now(),
            tools: Tools::default(),
            message: None,
            closed: None,
            asks: Vec::new(),
            touched: Vec::new(),
            task_ids: HashMap::new(),
            tail: None,
            window: None,
            streamed: false,
            status_seen: false,
            said: None,
            asked_mode: None,
            asked_at: None,
            gate: None,
            gate_tries: 0,
        }
    }

    fn heard(&mut self, fresh: bool) {
        let now = ade_core::time::now();
        let stale = self.session.heard_at.is_none_or(|heard| {
            now.signed_duration_since(heard).num_milliseconds() > HEARD_EVERY_MS
        });
        if fresh || stale {
            self.session.heard_at = Some(now);
        }
    }

    fn ask_mode(&mut self, mode: PermissionMode) {
        self.asked_mode = Some(mode);
        self.asked_at = Some(Instant::now());
        self.session.permission_mode = mode;
        self.session.agent_mode = None;
    }

    fn trace(&self, kind: TraceKind, summary: impl Into<String>) -> TraceEvent {
        TraceEvent::new(self.session.id, Stage::Direct, AGENT, kind, summary)
    }

    fn wake(&mut self) {
        if self.session.agent_status.is_ended() {
            self.session.agent_status = AgentStatus::Idle;
        }
    }

    fn working(&mut self, activity: impl Into<String>) {
        if self.session.agent_status.is_ended() {
            return;
        }
        self.session.activity = Some(activity.into());
        if self.asks.iter().any(Ask::is_waiting) {
            return;
        }
        self.session.agent_status = AgentStatus::Working;
        self.session.attention = None;
    }

    fn needs_you(&mut self, attention: impl Into<String>) {
        if self.session.agent_status.is_ended() {
            return;
        }
        self.session.agent_status = AgentStatus::NeedsYou;
        self.session.attention = Some(attention.into());
    }

    fn absorb(&mut self, common: &Common) -> Option<String> {
        if let Agent::Sub(id) = Agent::of(common) {
            self.crew.meet(&id, common.agent_type.as_deref());
            return None;
        }
        if !common.session_id.is_empty() {
            self.session.agent_session = Some(common.session_id.clone());
        }
        if let Some(transcript) = &common.transcript_path {
            self.session.transcript = Some(transcript.clone());
        }
        if let Some(model) = common.model.as_deref().filter(|model| self.is_news(model)) {
            self.session.model = Some(model.to_owned());
        }
        self.session.effort = common.effort.or(self.session.effort);
        if let Some(size) = common
            .context_window
            .and_then(|window| window.context_window_size)
            .filter(|size| *size > 0)
        {
            self.window = Some(size);
        }
        let mode = match common.permission_mode.as_deref() {
            Some("default" | "manual") => Some(PermissionMode::Default),
            Some("acceptEdits") => Some(PermissionMode::AcceptEdits),
            Some("plan") => Some(PermissionMode::Plan),
            Some("auto") => Some(PermissionMode::Auto),
            _ => None,
        };
        let mode = mode?;
        if self
            .asked_at
            .is_some_and(|asked| asked.elapsed() < MODE_GRACE)
        {
            return None;
        }
        self.asked_at = None;
        self.session.permission_mode = mode;
        self.session.agent_mode = Some(mode);
        let asked = self.asked_mode.take().filter(|asked| *asked != mode)?;
        Some(format!(
            "Claude Code is in {} mode, not {}",
            mode.label(),
            asked.label()
        ))
    }

    fn is_news(&self, model: &str) -> bool {
        self.session.model.as_deref().is_none_or(|known| {
            ModelChoice::named(model)
                .is_some_and(|choice| ModelChoice::named(known) != Some(choice))
        })
    }

    fn settle(&mut self, before: &TaskSession, bus: &EventBus) {
        self.session.waits_for_subagents = self.waits_for_subagents();
        if self.session != *before {
            self.session.touch();
            bus.publish_session(self.session.clone());
        }
    }

    fn learn(&mut self, heard: &TaskSession, bus: &EventBus) {
        let late = heard.updated_at <= self.session.updated_at;
        let ends = heard.agent_status.is_ended() && !self.session.agent_status.is_ended();
        if late && !ends {
            return;
        }
        if heard.agent_status.is_ended() {
            self.drop_checks(bus);
        }
        let mut merged = heard.clone();
        let ours = &self.session;
        if !heard.agent_status.is_ended() && !ours.agent_status.is_ended() {
            merged.agent_status = ours.agent_status;
            merged.activity.clone_from(&ours.activity);
            merged.attention.clone_from(&ours.attention);
        }
        merged.agent_mode = ours.agent_mode;
        merged.heard_at = ours.heard_at;
        merged.cleared_at = ours.cleared_at.max(heard.cleared_at);
        merged.turn_started_at = ours.turn_started_at;
        merged.waits_for_subagents = ours.waits_for_subagents;
        merged.gate_status = ours.gate_status;
        merged.tasks.clone_from(&ours.tasks);
        if heard.branch.is_none() {
            merged.diff = ours.diff;
        } else if !ours.prompt.is_empty() {
            merged.agent_status = match merged.agent_status {
                AgentStatus::Idle if merged.diff.files > 0 => AgentStatus::ReadyForReview,
                AgentStatus::ReadyForReview if merged.diff.files == 0 => AgentStatus::Idle,
                kept => kept,
            };
        }
        merged.context = ours.context.or(heard.context);
        merged.plan = ours.plan.or(heard.plan);
        merged.model = ours.model.clone().or_else(|| heard.model.clone());
        merged.effort = heard.effort.or(ours.effort);
        merged.agent_session = ours
            .agent_session
            .clone()
            .or_else(|| heard.agent_session.clone());
        merged.transcript = ours.transcript.clone().or_else(|| heard.transcript.clone());
        if !ours.prompt.is_empty() {
            merged.prompt.clone_from(&ours.prompt);
            merged.title.clone_from(&ours.title);
        }
        let differs = late || merged != *heard;
        self.session = merged;
        if differs {
            self.session.touch();
            bus.publish_session(self.session.clone());
        }
    }
}

pub(crate) struct Engine {
    bus: EventBus,
    sessions: HashMap<SessionId, Live>,
    checks: Checks,
}

impl Engine {
    pub(crate) fn new(bus: EventBus, checks: Checks) -> Self {
        Self {
            bus,
            sessions: HashMap::new(),
            checks,
        }
    }

    pub(crate) async fn run(
        mut self,
        mut subscription: BusSubscription,
        mut incoming: UnboundedReceiver<Incoming>,
    ) {
        let mut rounds = tokio::time::interval(ROUND);
        rounds.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                biased;
                heard = subscription.recv() => {
                    if !self.hear(heard) {
                        break;
                    }
                }
                message = incoming.recv() => {
                    let Some(message) = message else { break };
                    while let Some(heard) = subscription.try_recv() {
                        self.hear(heard);
                    }
                    self.take(message).await;
                }
                _ = rounds.tick() => {
                    let now = Instant::now();
                    self.sessions.values_mut().for_each(|live| live.notice_silence(now, &self.bus));
                }
            }
        }
    }

    fn hear(&mut self, heard: BusRecv) -> bool {
        match heard {
            BusRecv::Event(BusEvent::Session(session)) => {
                match self.sessions.get_mut(&session.id) {
                    Some(live) => {
                        live.learn(&session, &self.bus);
                        live.leave_if_ended(&self.bus);
                    }
                    None => {
                        self.sessions
                            .insert(session.id, Live::new(TaskSession::clone(&session)));
                    }
                }
            }
            BusRecv::Event(BusEvent::Reply(reply)) => {
                if let Some(live) = self.sessions.get_mut(&reply.session_id()) {
                    let before = live.session.clone();
                    live.reply(&reply, &self.bus);
                    live.settle(&before, &self.bus);
                }
            }
            BusRecv::Event(event @ (BusEvent::ProjectRemoved(_) | BusEvent::SessionDeleted(_))) => {
                self.forget(&event);
            }
            BusRecv::Closed => return false,
            _ => {}
        }
        true
    }

    async fn take(&mut self, message: Incoming) {
        let session = match &message {
            Incoming::Event { session, .. }
            | Incoming::Ask { session, .. }
            | Incoming::Abandoned { session, .. }
            | Incoming::Status { session, .. }
            | Incoming::Checked { session, .. } => *session,
        };
        let Some(live) = self.sessions.get_mut(&session) else {
            tracing::debug!(%session, "a hook named a session Usta does not know");
            return;
        };
        let before = live.session.clone();
        if !matches!(&message, Incoming::Checked { .. }) {
            live.heard(matches!(
                &message,
                Incoming::Event { event, .. } if matches!(event.kind, HookKind::SessionStart { .. })
            ));
        }
        if matches!(&message, Incoming::Event { .. } | Incoming::Ask { .. }) {
            live.stirred = Instant::now();
        }
        match message {
            Incoming::Checked { ask, step, .. } => live.checked(ask, step, &self.bus),
            Incoming::Ask {
                ask, event, answer, ..
            } if matches!(event.kind, HookKind::Stop { .. }) => {
                live.catch_up(&self.bus).await;
                live.absorb(&event.common);
                if let HookKind::Stop {
                    last_assistant_message,
                    background_tasks,
                    ..
                } = event.kind
                {
                    live.count_the_crew(&background_tasks, &self.bus);
                    let last = last_assistant_message.as_deref();
                    live.stop_asked(ask, last, answer, &self.checks, &self.bus);
                }
            }
            Incoming::Event { event, .. } => {
                if transcript::settles(&event.kind) {
                    live.catch_up(&self.bus).await;
                }
                let fresh = matches!(
                    &event.kind,
                    HookKind::SessionStart { source } if source != "resume"
                );
                live.handle(event, &self.bus);
                live.follow(fresh);
            }
            Incoming::Ask {
                ask,
                event,
                replaces,
                answer,
                ..
            } => live.ask(ask, event, replaces, answer, &self.bus),
            Incoming::Abandoned { ask, expired, .. } => {
                live.abandon(ask, expired, &self.bus);
                live.checks_abandoned(ask, &self.bus);
            }
            Incoming::Status { status, line, .. } => {
                live.status_seen = true;
                live.status(&status);
                let _ = line.send(status.line());
            }
        }
        live.settle(&before, &self.bus);
    }
}
