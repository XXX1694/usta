mod asks;
mod events;
mod messages;
mod questions;
mod tools;
mod transcript;

use std::collections::HashMap;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, EventBus, PermissionMode, SessionId, Stage,
    TaskSession, TraceEvent, TraceKind,
};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::event::{Common, HookKind};
use crate::server::Incoming;
use crate::transcript::Tail;

use asks::Ask;
use messages::Streaming;

const AGENT: &str = "claude";

pub(crate) struct Live {
    session: TaskSession,
    tools: HashMap<String, TraceEvent>,
    message: Option<Streaming>,
    asks: Vec<Ask>,
    touched: Vec<String>,
    task_ids: HashMap<String, String>,
    tail: Option<Tail>,
    window: Option<u64>,
    streamed: bool,
    status_seen: bool,
    said: Option<String>,
    asked_mode: Option<PermissionMode>,
}

impl Live {
    fn new(session: TaskSession) -> Self {
        Self {
            session,
            tools: HashMap::new(),
            message: None,
            asks: Vec::new(),
            touched: Vec::new(),
            task_ids: HashMap::new(),
            tail: None,
            window: None,
            streamed: false,
            status_seen: false,
            said: None,
            asked_mode: None,
        }
    }

    fn trace(&self, kind: TraceKind, summary: impl Into<String>) -> TraceEvent {
        TraceEvent::new(self.session.id, Stage::Direct, AGENT, kind, summary)
    }

    fn working(&mut self, activity: impl Into<String>) {
        self.session.agent_status = AgentStatus::Working;
        self.session.activity = Some(activity.into());
        self.session.attention = None;
    }

    fn needs_you(&mut self, attention: impl Into<String>) {
        self.session.agent_status = AgentStatus::NeedsYou;
        self.session.attention = Some(attention.into());
    }

    fn absorb(&mut self, common: &Common) -> Option<String> {
        if common.agent_id.is_some() {
            return None;
        }
        if !common.session_id.is_empty() {
            self.session.agent_session = Some(common.session_id.clone());
        }
        if let Some(transcript) = &common.transcript_path {
            self.session.transcript = Some(transcript.clone());
        }
        if self.session.model.is_none() {
            self.session.model.clone_from(&common.model);
        }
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
        self.session.permission_mode = mode;
        let asked = self.asked_mode.take().filter(|asked| *asked != mode)?;
        Some(format!(
            "Claude Code is in {} mode, not {}",
            mode.label(),
            asked.label()
        ))
    }

    fn settle(&mut self, before: &TaskSession, bus: &EventBus) {
        if self.session != *before {
            self.session.touch();
            bus.publish_session(self.session.clone());
        }
    }

    fn learn(&mut self, heard: &TaskSession, bus: &EventBus) {
        if heard.updated_at <= self.session.updated_at {
            return;
        }
        let mut merged = heard.clone();
        let ours = &self.session;
        merged.tasks.clone_from(&ours.tasks);
        merged.diff = ours.diff;
        merged.context = ours.context.or(heard.context);
        merged.plan = ours.plan.or(heard.plan);
        merged.model = ours.model.clone().or_else(|| heard.model.clone());
        merged.agent_session = ours
            .agent_session
            .clone()
            .or_else(|| heard.agent_session.clone());
        merged.transcript = ours.transcript.clone().or_else(|| heard.transcript.clone());
        if !ours.prompt.is_empty() {
            merged.prompt.clone_from(&ours.prompt);
            merged.title.clone_from(&ours.title);
        }
        let differs = merged != *heard;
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
}

impl Engine {
    pub(crate) fn new(bus: EventBus) -> Self {
        Self {
            bus,
            sessions: HashMap::new(),
        }
    }

    pub(crate) async fn run(
        mut self,
        mut subscription: BusSubscription,
        mut incoming: UnboundedReceiver<Incoming>,
    ) {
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
            }
        }
    }

    fn hear(&mut self, heard: BusRecv) -> bool {
        match heard {
            BusRecv::Event(BusEvent::Session(session)) => {
                match self.sessions.get_mut(&session.id) {
                    Some(live) => live.learn(&session, &self.bus),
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
            | Incoming::Status { session, .. } => *session,
        };
        let Some(live) = self.sessions.get_mut(&session) else {
            tracing::debug!(%session, "a hook named a session Usta does not know");
            return;
        };
        let before = live.session.clone();
        match message {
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
                ask, event, answer, ..
            } => live.ask(ask, event, answer, &self.bus),
            Incoming::Abandoned { ask, .. } => live.abandon(ask, &self.bus),
            Incoming::Status { status, line, .. } => {
                live.status_seen = true;
                live.status(&status);
                let _ = line.send(status.line());
            }
        }
        live.settle(&before, &self.bus);
    }
}
