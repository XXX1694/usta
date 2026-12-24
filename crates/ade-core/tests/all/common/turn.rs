use std::sync::Arc;

use ade_core::{
    EventId, SessionId, Stage, Subagent, Timeline, TimelineChange, TimelineItem, ToolStatus,
    TraceEvent, TraceKind, TracePayload,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

pub const APART: &str = r#"{"isAsync":true,"status":"async_launched","agentId":"a1"}"#;

pub struct Turn {
    pub session: SessionId,
    pub clock: DateTime<Utc>,
    pub timeline: Timeline,
}

impl Turn {
    pub fn new() -> Self {
        Self {
            session: SessionId::new(),
            clock: DateTime::from_timestamp(1_800_000_000, 0).unwrap(),
            timeline: Timeline::default(),
        }
    }

    pub fn event(&mut self, kind: TraceKind, summary: &str) -> TraceEvent {
        self.clock += TimeDelta::seconds(1);
        TraceEvent::new(self.session, Stage::Direct, "claude", kind, summary)
            .with_timestamps(self.clock, Some(self.clock))
    }

    pub fn read(&mut self, target: &str) -> TraceEvent {
        self.event(TraceKind::ToolCall, "Read")
            .with_payload(TracePayload::Tool {
                tool: "Read".to_owned(),
                input: json!({ "file_path": target }),
                output: Some("…".to_owned()),
                status: ToolStatus::Completed,
            })
    }

    pub fn launch(&mut self, task: &str, status: ToolStatus, output: Option<&str>) -> TraceEvent {
        let mut launch = self
            .event(TraceKind::Subagent, task)
            .with_payload(TracePayload::Tool {
                tool: "Agent".to_owned(),
                input: json!({ "description": task, "subagent_type": "Explore" }),
                output: output.map(str::to_owned),
                status,
            });
        if status == ToolStatus::Running {
            launch.finished_at = None;
        }
        launch
    }

    pub fn apart(&mut self, task: &str) -> TraceEvent {
        self.launch(task, ToolStatus::Completed, Some(APART))
    }

    pub fn report(&mut self, of: EventId, summary: &str, text: &str) -> TraceEvent {
        by(
            of,
            self.event(TraceKind::Subagent, summary)
                .with_payload(TracePayload::Text {
                    text: text.to_owned(),
                }),
        )
    }

    pub fn push(&mut self, event: TraceEvent) -> Option<TimelineChange> {
        self.timeline.apply(Arc::new(event))
    }

    pub fn subagent(&self, at: usize) -> &Subagent {
        match &self.timeline.items()[at] {
            TimelineItem::Subagent(subagent) => subagent,
            other => panic!("expected a subagent, got {other:?}"),
        }
    }
}

pub fn by(agent: EventId, event: TraceEvent) -> TraceEvent {
    let mut event = event.with_parent(agent);
    event.agent = "Explore".to_owned();
    event
}
