use std::sync::Arc;

use ade_core::{
    EventId, PermissionDecision, QuestionAnswer, SessionId, Stage, Subagent, SubagentState,
    Timeline, TimelineChange, TimelineItem, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

const APART: &str = r#"{"isAsync":true,"status":"async_launched","agentId":"a1"}"#;

struct Turn {
    session: SessionId,
    clock: DateTime<Utc>,
    timeline: Timeline,
}

impl Turn {
    fn new() -> Self {
        Self {
            session: SessionId::new(),
            clock: DateTime::from_timestamp(1_800_000_000, 0).unwrap(),
            timeline: Timeline::default(),
        }
    }

    fn event(&mut self, kind: TraceKind, summary: &str) -> TraceEvent {
        self.clock += TimeDelta::seconds(1);
        TraceEvent::new(self.session, Stage::Direct, "claude", kind, summary)
            .with_timestamps(self.clock, Some(self.clock))
    }

    fn launch(&mut self, task: &str) -> EventId {
        let launch = self
            .event(TraceKind::Subagent, task)
            .with_payload(TracePayload::Tool {
                tool: "Agent".to_owned(),
                input: json!({ "description": task, "subagent_type": "Explore" }),
                output: Some(APART.to_owned()),
                status: ToolStatus::Completed,
            });
        let id = launch.id;
        self.push(launch);
        id
    }

    fn ran(&mut self, by: Option<EventId>, command: &str) -> TraceEvent {
        let mut ran = self
            .event(TraceKind::Command, command)
            .with_payload(TracePayload::Command {
                command: command.to_owned(),
                exit_code: Some(0),
                output: String::new(),
            });
        ran.parent_id = by;
        ran
    }

    fn asks(&mut self, by: Option<EventId>, request: &str) -> TraceEvent {
        let mut asks =
            self.event(TraceKind::Permission, "Bash")
                .with_payload(TracePayload::Permission {
                    request_id: request.to_owned(),
                    tool: "Bash".to_owned(),
                    detail: "make".to_owned(),
                    asked: None,
                    decision: None,
                    settled: None,
                });
        asks.finished_at = None;
        asks.parent_id = by;
        asks
    }

    fn push(&mut self, event: TraceEvent) -> Option<TimelineChange> {
        self.timeline.apply(Arc::new(event))
    }

    fn subagent(&self, at: usize) -> &Subagent {
        match &self.timeline.items()[at] {
            TimelineItem::Subagent(subagent) => subagent,
            other => panic!("expected a subagent, got {other:?}"),
        }
    }
}

fn answered(asks: &TraceEvent, with: PermissionDecision) -> TraceEvent {
    let mut answered = asks.clone();
    if let TracePayload::Permission { decision, .. } = &mut answered.payload {
        *decision = Some(with);
    }
    answered.finished_at = Some(answered.started_at + TimeDelta::seconds(5));
    answered
}

#[test]
fn an_answered_card_goes_from_the_main_flow_into_its_block() {
    let mut turn = Turn::new();
    let (one, two) = (turn.launch("Add sub"), turn.launch("Add tests"));
    let step = turn.ran(Some(one), "ls");
    turn.push(step);
    let asks = turn.asks(Some(one), "r1");
    assert_eq!(
        turn.push(asks.clone()),
        Some(TimelineChange::Added { at: 2 })
    );
    let other = turn.asks(Some(two), "r2");
    turn.push(other.clone());
    let own = turn.ran(None, "cargo check");
    let own_id = own.id;
    turn.push(own);
    assert_eq!(turn.timeline.len(), 5);

    let allowed = answered(&asks, PermissionDecision::AllowOnce);
    assert_eq!(
        turn.push(allowed.clone()),
        Some(TimelineChange::Moved {
            item: asks.id,
            from: 2,
            to: 0
        })
    );

    assert_eq!(turn.timeline.len(), 4);
    assert_eq!(turn.subagent(0).state(), SubagentState::Working);
    assert_eq!(turn.subagent(1).state(), SubagentState::Waiting);
    assert!(matches!(
        turn.subagent(0).items(),
        [TimelineItem::Row(_), TimelineItem::Permission(_)]
    ));
    assert_eq!(turn.subagent(0).steps(), 1, "an answer is not a step");
    assert_eq!(turn.subagent(0).denied(), 0);
    assert_eq!(
        turn.timeline.event(asks.id),
        Some(&Arc::new(allowed.clone()))
    );
    assert_eq!(turn.timeline.event(own_id).unwrap().id, own_id);
    assert_eq!(
        turn.timeline.awaiting_user().map(TimelineItem::key),
        Some(other.id)
    );
    assert_eq!(
        turn.push(allowed),
        Some(TimelineChange::Changed { at: 0 }),
        "told again, it stays where it is"
    );
    let more = turn.ran(None, "cargo test");
    assert_eq!(turn.push(more), Some(TimelineChange::Changed { at: 3 }));
}

#[test]
fn a_block_counts_what_was_denied_even_when_its_steps_are_trimmed() {
    let mut turn = Turn::new();
    let agent = turn.launch("Add sub");
    let asks = turn.asks(Some(agent), "r1");
    turn.push(asks.clone());
    let denied = answered(&asks, PermissionDecision::Deny);
    turn.push(denied.clone());
    turn.push(denied);
    let cancelled = turn.asks(Some(agent), "r2");
    turn.push(cancelled.clone());
    turn.push(answered(&cancelled, PermissionDecision::Cancelled));
    assert_eq!(turn.subagent(0).denied(), 1);
    for at in 0..90 {
        let said = turn.event(TraceKind::Error, &format!("error {at}"));
        turn.push(said.with_parent(agent));
    }
    assert!(turn.subagent(0).trimmed() > 0);
    assert_eq!(turn.subagent(0).denied(), 1);
}

#[test]
fn an_answered_question_of_a_subagent_goes_with_its_steps() {
    let mut turn = Turn::new();
    let agent = turn.launch("Add sub");
    let payload = |answer| TracePayload::Question {
        request_id: "q1".to_owned(),
        question: "Which one?".to_owned(),
        options: vec!["One".to_owned()],
        several: None,
        answer,
        about: Vec::new(),
        settled: None,
    };
    let asks = turn
        .event(TraceKind::Question, "Which one?")
        .with_parent(agent);
    let answer = asks
        .clone()
        .with_payload(payload(Some(QuestionAnswer::Chosen { index: 0 })));
    turn.push(asks.with_payload(payload(None)));
    assert_eq!(turn.subagent(0).state(), SubagentState::Waiting);
    turn.push(answer);
    assert_eq!(turn.timeline.len(), 1);
    assert!(matches!(
        turn.subagent(0).items(),
        [TimelineItem::Question(_)]
    ));
}

#[test]
fn the_main_agents_answers_stay_in_the_main_flow() {
    let mut turn = Turn::new();
    turn.launch("Add sub");
    let asks = turn.asks(None, "r1");
    turn.push(asks.clone());
    let denied = answered(&asks, PermissionDecision::Deny);
    assert_eq!(turn.push(denied), Some(TimelineChange::Changed { at: 1 }));
    assert_eq!(turn.timeline.len(), 2);
}

#[test]
fn a_stored_answer_reads_the_same_as_a_live_one() {
    let mut live = Turn::new();
    let agent = live.launch("Add sub");
    let step = live.ran(Some(agent), "ls");
    let asks = live.asks(Some(agent), "r1");
    let denied = answered(&asks, PermissionDecision::Deny);
    live.push(step.clone());
    live.push(asks);
    live.push(denied.clone());

    let launch = live.timeline.event(agent).unwrap().clone();
    let stored = Timeline::from_events([launch, Arc::new(step), Arc::new(denied)]);
    assert_eq!(live.timeline.items(), stored.items());
}

#[test]
fn a_card_cancelled_after_everything_stopped_wakes_nobody() {
    let mut turn = Turn::new();
    let agent = turn.launch("Add sub");
    let step = turn.ran(Some(agent), "ls");
    turn.push(step);
    let asks = turn.asks(Some(agent), "r1");
    turn.push(asks.clone());
    assert!(turn.timeline.subagents_left());
    turn.push(answered(&asks, PermissionDecision::Cancelled));
    assert_eq!(turn.subagent(0).state(), SubagentState::Left);
}
