use ade_core::{
    Delivery, EventId, PermissionDecision, Picture, Team, Teams, Toll, ToolStatus, TraceEvent,
    TraceKind, TracePayload,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};

use super::turn::{Turn, by};

pub struct Crew {
    pub turn: Turn,
    pub told: Vec<TraceEvent>,
}

impl Crew {
    pub fn asked(goal: &str) -> Self {
        let mut crew = Self {
            turn: Turn::new(),
            told: Vec::new(),
        };
        crew.prompt(goal);
        crew
    }

    pub fn now(&self) -> DateTime<Utc> {
        self.turn.clock
    }

    pub fn pass(&mut self, seconds: i64) {
        self.turn.clock += TimeDelta::seconds(seconds);
    }

    pub fn tell(&mut self, event: TraceEvent) -> EventId {
        let id = event.id;
        match self.told.iter_mut().find(|known| known.id == id) {
            Some(known) => *known = event,
            None => self.told.push(event),
        }
        id
    }

    pub fn prompt(&mut self, text: &str) {
        let prompt = self.turn.event(TraceKind::Prompt, text);
        self.tell(prompt);
    }

    pub fn launch(&mut self, input: Value) -> EventId {
        self.launch_by(None, "a1", input)
    }

    pub fn launch_by(&mut self, outer: Option<EventId>, agent: &str, input: Value) -> EventId {
        let task = input["description"].as_str().unwrap_or_default().to_owned();
        let output = json!({ "status": "async_launched", "agentId": agent });
        let mut launch =
            self.turn
                .event(TraceKind::Subagent, &task)
                .with_payload(TracePayload::Tool {
                    tool: "Agent".to_owned(),
                    input,
                    output: Some(output.to_string()),
                    status: ToolStatus::Completed,
                });
        launch.parent_id = outer;
        self.tell(launch)
    }

    pub fn waited_for(&mut self, task: &str) -> TraceEvent {
        let launch = self.turn.launch(task, ToolStatus::Running, None);
        self.tell(launch.clone());
        launch
    }

    pub fn comes_back(&mut self, launch: &TraceEvent, said: &str) {
        let done = self
            .turn
            .launch(&launch.summary, ToolStatus::Completed, Some(said));
        let mut back = launch.clone().with_payload(done.payload);
        back.finished_at = Some(self.now());
        self.tell(back);
    }

    pub fn reads(&mut self, who: Option<EventId>, path: &str) -> EventId {
        let step = self.turn.read(path);
        self.tell(whose(who, step))
    }

    pub fn runs(&mut self, who: Option<EventId>, command: &str) -> TraceEvent {
        let mut step = self.turn.event(TraceKind::Command, command);
        step = step.with_payload(TracePayload::Command {
            command: command.to_owned(),
            exit_code: None,
            output: String::new(),
        });
        step.finished_at = None;
        let step = whose(who, step);
        self.tell(step.clone());
        step
    }

    pub fn edits(&mut self, who: Option<EventId>, path: &str) {
        let step =
            self.turn
                .event(TraceKind::FileEdit, path)
                .with_payload(TracePayload::FileEdit {
                    path: path.to_owned(),
                    added: 3,
                    removed: 1,
                    diff: "@@ -1 +1 @@".to_owned(),
                });
        self.tell(whose(who, step));
    }

    pub fn writes(
        &mut self,
        who: Option<EventId>,
        (to, member): (&str, Option<EventId>),
        delivery: Delivery,
    ) -> EventId {
        let letter =
            self.turn
                .event(TraceKind::Letter, "A line")
                .with_payload(TracePayload::Letter {
                    to: to.to_owned(),
                    member,
                    text: "The whole of it".to_owned(),
                    delivery,
                });
        self.tell(whose(who, letter))
    }

    pub fn asks(&mut self, who: EventId, decision: Option<PermissionDecision>) -> TraceEvent {
        let mut card =
            self.turn
                .event(TraceKind::Permission, "Bash")
                .with_payload(TracePayload::Permission {
                    request_id: "one".to_owned(),
                    tool: "Bash".to_owned(),
                    detail: "make".to_owned(),
                    asked: None,
                    decision,
                    settled: None,
                });
        card.finished_at = None;
        let card = by(who, card);
        self.tell(card.clone());
        card
    }

    pub fn reports(&mut self, who: EventId, text: &str, tokens: Option<u64>) -> EventId {
        self.reports_as(who, "Subagent reported back", text, tokens)
    }

    pub fn reports_as(
        &mut self,
        who: EventId,
        summary: &str,
        text: &str,
        tokens: Option<u64>,
    ) -> EventId {
        let report =
            self.turn
                .event(TraceKind::Subagent, summary)
                .with_payload(TracePayload::Report {
                    agent: Some("a1".to_owned()),
                    text: text.to_owned(),
                    under: None,
                    toll: tokens.map(|tokens| Toll {
                        tokens,
                        ..Toll::default()
                    }),
                });
        self.tell(by(who, report))
    }

    pub fn teams(&self) -> Teams {
        Teams::from_events(&self.told)
    }

    pub fn team(&self) -> Team {
        self.teams().latest().cloned().unwrap_or_default()
    }

    pub fn picture(&self) -> Picture {
        self.team().picture(self.now())
    }
}

pub fn whose(who: Option<EventId>, event: TraceEvent) -> TraceEvent {
    match who {
        Some(who) => by(who, event),
        None => event,
    }
}
