mod afterwards;
mod again;
mod answers;
mod asks;
mod brief;
mod crew;
mod events;
mod gates;
mod goal;
mod guests;
mod hand_in;
mod handover;
mod hushed;
mod in_terminal;
mod keeper;
mod learn;
mod letters;
mod loops;
mod messages;
mod neighbours;
mod phone;
mod post;
mod questions;
mod recall;
mod room;
mod roster;
mod running;
mod strangers;
mod switchboard;
mod tools;
mod transcript;
mod trouble;
mod turn;
mod verdict;
mod whisper;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use ade_core::{
    AgentStatus, EventBus, Line, PermissionMode, PhoneLink, Stage, TaskSession, TraceEvent,
    TraceKind,
};
use tokio::time::Instant;

use crate::transcript::Tail;

use asks::Ask;
use crew::Crew;
use gates::{GateMemory, GateRun};
use in_terminal::InTerminal;
use loops::Loops;
use messages::Streaming;
use recall::Recall;
use roster::Roster;
use running::Tools;
use turn::{Compaction, StepOver, Turn};

pub(crate) use gates::{Checks, Step};
pub(crate) use keeper::{Told, a_call_begins};
pub(crate) use neighbours::{Calling, Neighbours};
pub use recall::Recalls;
pub(crate) use switchboard::Engine;
pub use verdict::DENIED;

const MODE_GRACE: Duration = Duration::from_millis(300);
const HEARD_EVERY_MS: i64 = 30_000;

pub(crate) struct Live {
    session: TaskSession,
    crew: Crew,
    recall: Recall,
    roster: Roster,
    turn: Turn,
    compaction: Option<Compaction>,
    stirred: Instant,
    hooked: Option<Instant>,
    tools: Tools,
    in_terminal: InTerminal,
    message: Option<Streaming>,
    thought: Option<(String, TraceEvent)>,
    closed: Option<Streaming>,
    asks: Vec<Ask>,
    touched: Vec<String>,
    task_ids: HashMap<String, String>,
    tail: Option<Tail>,
    window: Option<u64>,
    streamed: bool,
    status_seen: bool,
    said: Option<String>,
    said_since_the_prompt: bool,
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
    hands: keeper::Hands,
    at_hand: Option<TaskSession>,
    stands_at: Option<PathBuf>,
    real_root: Option<(PathBuf, PathBuf)>,
    step_over: Option<StepOver>,
    hooks_without_a_phone: u8,
    verdict: goal::Verdict,
}

impl Live {
    fn new(session: TaskSession) -> Self {
        let hooked = session.heard_at.map(|_| Instant::now());
        Self {
            session,
            crew: Crew::default(),
            recall: Recall::default(),
            roster: Roster::default(),
            turn: Turn::default(),
            compaction: None,
            stirred: Instant::now(),
            hooked,
            tools: Tools::default(),
            in_terminal: InTerminal::default(),
            message: None,
            thought: None,
            closed: None,
            asks: Vec::new(),
            touched: Vec::new(),
            task_ids: HashMap::new(),
            tail: None,
            window: None,
            streamed: false,
            status_seen: false,
            said: None,
            said_since_the_prompt: false,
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
            hands: keeper::Hands::default(),
            at_hand: None,
            stands_at: None,
            real_root: None,
            step_over: None,
            hooks_without_a_phone: 0,
            verdict: goal::Verdict::default(),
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

    fn trace(&self, kind: TraceKind, summary: impl Into<Line>) -> TraceEvent {
        let agent = self.session.goes_by();
        TraceEvent::new(self.session.id, Stage::Direct, agent, kind, summary)
    }

    fn wake(&mut self) {
        if self.session.agent_status.is_ended() {
            self.session.agent_status = AgentStatus::Idle;
        }
    }

    fn working(&mut self, activity: impl Into<Line>) {
        if self.session.agent_status.is_ended() {
            return;
        }
        self.session.does(activity);
        if self.asks.iter().any(Ask::is_waiting) {
            return;
        }
        self.session.agent_status = AgentStatus::Working;
        self.session.asks_for_nothing();
    }

    fn needs_you(&mut self, attention: impl Into<Line>) {
        if self.session.agent_status.is_ended() {
            return;
        }
        self.session.agent_status = AgentStatus::NeedsYou;
        self.session.asks_for(attention);
    }

    fn settle(&mut self, before: &TaskSession, bus: &EventBus) {
        self.session.waits_for_subagents = self.waits_for_subagents();
        if self.session.agent_status.is_ended() {
            self.session.phone.link = PhoneLink::Off;
        }
        self.session.may_have_come_to_rest(before.agent_status);
        if self.session != *before {
            self.session.touch();
            bus.publish_session(self.session.clone());
        }
    }
}
