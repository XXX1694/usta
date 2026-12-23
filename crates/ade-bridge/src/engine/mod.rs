mod asks;
mod brief;
mod crew;
mod events;
mod folders;
mod forget;
mod gates;
mod hand_in;
mod handover;
mod in_terminal;
mod keeper;
mod learn;
mod letters;
mod loops;
mod messages;
mod questions;
mod roster;
mod running;
mod tools;
mod transcript;
mod trouble;
mod turn;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, EventBus, PermissionMode, SessionId, Stage,
    TaskSession, TraceEvent, TraceKind, UserReply,
};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::event::HookKind;
use crate::server::Incoming;
use crate::transcript::Tail;

use asks::Ask;
use crew::Crew;
use gates::{GateMemory, GateRun};
use in_terminal::InTerminal;
use keeper::Teller;
use loops::Loops;
use messages::Streaming;
use roster::Roster;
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
    roster: Roster,
    turn: Turn,
    compaction: Option<Compaction>,
    stirred: Instant,
    tools: Tools,
    in_terminal: InTerminal,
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
    asked_lately: Option<Instant>,
    gate_memory: GateMemory,
    loops: Loops,
    asked: Option<String>,
    brought_back: Option<String>,
    not_kept: Option<String>,
}

impl Live {
    fn new(session: TaskSession) -> Self {
        Self {
            session,
            crew: Crew::default(),
            roster: Roster::default(),
            turn: Turn::default(),
            compaction: None,
            stirred: Instant::now(),
            tools: Tools::default(),
            in_terminal: InTerminal::default(),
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
            asked_lately: None,
            gate_memory: GateMemory::default(),
            loops: Loops::default(),
            asked: None,
            brought_back: None,
            not_kept: None,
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

    fn settle(&mut self, before: &TaskSession, bus: &EventBus) {
        self.session.waits_for_subagents = self.waits_for_subagents();
        if self.session != *before {
            self.session.touch();
            bus.publish_session(self.session.clone());
        }
    }
}

pub(crate) struct Engine {
    bus: EventBus,
    sessions: HashMap<SessionId, Live>,
    checks: Checks,
    teller: Option<Teller>,
    swept: HashSet<PathBuf>,
}

impl Engine {
    pub(crate) fn new(bus: EventBus, checks: Checks) -> Self {
        Self {
            bus,
            sessions: HashMap::new(),
            checks,
            teller: None,
            swept: HashSet::new(),
        }
    }

    pub(crate) async fn run(
        mut self,
        mut subscription: BusSubscription,
        mut incoming: UnboundedReceiver<Incoming>,
    ) {
        let (teller, mut told) = tokio::sync::mpsc::unbounded_channel();
        self.teller = Some(teller);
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
                Some(told) = told.recv() => self.learn_of_files(told),
                _ = rounds.tick() => {
                    let now = Instant::now();
                    for live in self.sessions.values_mut() {
                        live.notice_silent_subagents(now, &self.bus);
                        live.notice_silence(now, &self.bus);
                    }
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
                    None => self.meet(&session),
                }
            }
            BusRecv::Event(BusEvent::Reply(reply)) => {
                if let Some(live) = self.sessions.get_mut(&reply.session_id()) {
                    let before = live.session.clone();
                    if !matches!(&*reply, UserReply::AnsweredInTerminal { .. }) {
                        live.asked_lately = Some(Instant::now());
                    }
                    live.reply(&reply, &self.bus);
                    live.settle(&before, &self.bus);
                }
            }
            BusRecv::Event(BusEvent::GoBack(wanted)) => self.go_back(&wanted),
            BusRecv::Event(event @ (BusEvent::ProjectRemoved(_) | BusEvent::SessionDeleted(_))) => {
                self.forget_files(&event);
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
            Incoming::AreYouThere(_) => {
                if let Incoming::AreYouThere(asked) = message {
                    let _ = asked.send(());
                }
                return;
            }
        };
        let Some(live) = self.sessions.get_mut(&session) else {
            tracing::debug!(%session, "a hook named a session Usta does not know");
            return;
        };
        let before = live.session.clone();
        let kind = match &message {
            Incoming::Event { event, .. } => Some(&event.kind),
            _ => None,
        };
        let says_nothing_of_life = matches!(&message, Incoming::Checked { .. })
            || matches!(kind, Some(HookKind::SessionEnd { .. }));
        if !says_nothing_of_life {
            live.heard(matches!(kind, Some(HookKind::SessionStart { .. })));
        }
        if matches!(&message, Incoming::Event { .. } | Incoming::Ask { .. }) {
            live.stirred = Instant::now();
        }
        if matches!(&message, Incoming::Ask { .. }) {
            live.asked_lately = Some(Instant::now());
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
                    let scratch = event.common.scratchpad_dir.as_deref();
                    live.gate_memory.keeps_logs_in(scratch);
                    live.stop_asked(ask, last, answer, &self.checks, &self.bus);
                }
            }
            Incoming::Ask { event, answer, .. }
                if matches!(event.kind, HookKind::UserPromptSubmit { .. }) =>
            {
                live.absorb(&event.common);
                if let HookKind::UserPromptSubmit { prompt } = event.kind {
                    live.keep_files(&prompt, answer, &self.bus, self.teller.clone());
                }
            }
            Incoming::Ask { event, answer, .. }
                if matches!(event.kind, HookKind::SessionStart { .. }) =>
            {
                live.absorb(&event.common);
                keeper::warm_up(live.session.id, live.session.project_root.clone());
                let plan = match live.session.project_id {
                    Some(project) => self.checks.approved(project).await,
                    None => None,
                };
                if let HookKind::SessionStart { source } = event.kind {
                    let named = plan.as_ref().and_then(brief::named);
                    let brief = live.brief_at_start(&source, named);
                    tokio::spawn(async move { answer.send(brief.told().await) });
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
                looked,
                answer,
                ..
            } => live.ask(ask, event, looked, answer, &self.bus),
            Incoming::Abandoned { ask, expired, .. } => {
                live.abandon(ask, expired, &self.bus);
                live.checks_abandoned(ask, &self.bus);
            }
            Incoming::Status { status, line, .. } => {
                live.status_seen = true;
                live.status(&status);
                let _ = line.send(status.line());
            }
            Incoming::AreYouThere(_) => {}
        }
        live.settle(&before, &self.bus);
    }
}
