use serde_json::json;

use super::{Runner, stage_of};
use crate::activity::{ActivityItem, ActivityState};
use crate::demo::script::{Part, Step};
use crate::ids::EventId;
use crate::session::AgentStatus;
use crate::trace::{ToolStatus, TraceEvent, TraceKind, TracePayload};

const REPORTED: &str = "Subagent reported back";
const LAUNCHED: &str = r#"{"isAsync":true,"status":"async_launched"}"#;
const MAIN_ROLES: [&str; 2] = ["Gate", "Codex"];

#[derive(Default)]
pub(super) struct Duty {
    pub(super) activity: Option<ActivityItem>,
    pub(super) launch: Option<EventId>,
}

impl Runner {
    pub(super) fn begin(&mut self, role: &'static str, text: &'static str) {
        self.close_activity(ActivityState::Done, None);
        self.duty = self.sent(role, text);
        self.session.stage = stage_of(role);
        self.session.agent_status = AgentStatus::Working;
        self.session.activity = self.duty.activity.as_ref().map(ActivityItem::line);
        self.publish_session();
    }

    fn sent(&mut self, role: &'static str, text: &'static str) -> Duty {
        let activity = ActivityItem::new(self.session.id, role, text);
        self.bus.publish_activity(activity.clone());
        let launch = (!MAIN_ROLES.contains(&role)).then(|| self.launch(role, text));
        Duty {
            activity: Some(activity),
            launch,
        }
    }

    fn launch(&self, role: &str, text: &str) -> EventId {
        let task = capitalized(text);
        let launch = TraceEvent::new(
            self.session.id,
            self.session.stage,
            self.track.agent.label(),
            TraceKind::Subagent,
            task.clone(),
        )
        .with_payload(TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: json!({ "description": task, "subagent_type": role.to_lowercase() }),
            output: Some(LAUNCHED.to_owned()),
            status: ToolStatus::Completed,
        });
        let id = launch.id;
        self.bus.publish_trace(launch.finished());
        id
    }

    pub(super) fn close_activity(&mut self, state: ActivityState, text: Option<&str>) {
        let report = text.map(|text| format!("{}.", capitalized(text)));
        self.end_duty(state, text, report.as_deref());
        self.publish_session();
    }

    fn end_duty(&mut self, state: ActivityState, text: Option<&str>, report: Option<&str>) {
        let duty = std::mem::take(&mut self.duty);
        let Some(mut activity) = duty.activity else {
            return;
        };
        if let Some(launch) = duty.launch {
            let text = report.map_or_else(|| capitalized(&activity.text), str::to_owned);
            let report = TraceEvent::new(
                self.session.id,
                self.session.stage,
                activity.role.to_lowercase(),
                TraceKind::Subagent,
                REPORTED,
            )
            .with_parent(launch)
            .with_payload(TracePayload::Text { text });
            self.bus.publish_trace(report.finished());
        }
        if let Some(text) = text {
            activity.text = text.to_owned();
        }
        activity.set_state(state);
        self.session.activity = Some(activity.line());
        self.bus.publish_activity(activity);
    }

    pub(super) async fn together(&mut self, parts: &'static [Part]) {
        self.close_activity(ActivityState::Done, None);
        let mut duties: Vec<(&'static Part, &'static [Step], Duty)> = parts
            .iter()
            .map(|part| (part, part.steps, self.sent(part.role, part.text)))
            .collect();
        while !duties.is_empty() {
            self.count_working(duties.len());
            for (part, left, duty) in &mut duties {
                self.duty = std::mem::take(duty);
                if let Some((next, rest)) = left.split_first() {
                    Box::pin(self.play(next)).await;
                    *left = rest;
                }
                if left.is_empty() {
                    self.end_duty(ActivityState::Done, Some(part.ended), Some(part.report));
                } else {
                    *duty = std::mem::take(&mut self.duty);
                }
                self.pause().await;
            }
            duties.retain(|(_, left, _)| !left.is_empty());
        }
        self.session.waits_for_subagents = false;
        self.publish_session();
    }

    fn count_working(&mut self, working: usize) {
        self.session.waits_for_subagents = true;
        self.session.activity = Some(match working {
            1 => "1 subagent is working".to_owned(),
            many => format!("{many} subagents are working"),
        });
        self.publish_session();
    }
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}
