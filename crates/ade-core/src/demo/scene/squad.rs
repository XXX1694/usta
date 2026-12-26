use serde_json::json;

use super::beat::{Act, Hire, Who};
use super::teller::{Member, Teller};
use super::tongue::in_the_tongue;
use crate::ids::EventId;
use crate::letter::Delivery;
use crate::session::AgentStatus;
use crate::toll::Toll;
use crate::trace::{PermissionDecision, ToolStatus, TraceEvent, TraceKind, TracePayload};

const REPORTED: &str = "Subagent reported back";

impl Teller {
    pub(super) fn act(&mut self, acts: &'static [Act]) {
        let began = self.at;
        for Act(after, step) in acts {
            self.at = began;
            self.pass(i64::from(*after));
            self.make(step);
        }
    }

    fn by(&self, who: Who) -> Option<Member> {
        match who {
            Who::Main => None,
            Who::Helper(at) => self.crew.get(at).cloned(),
        }
    }

    fn told_by(&mut self, who: Who, kind: TraceKind, summary: &str) -> TraceEvent {
        let by = self.by(who);
        let agent = by.as_ref().map_or(self.main, |by| by.agent.as_str());
        let mut event = self.event(agent, kind, summary);
        event.parent_id = by.as_ref().map(|by| by.launch);
        event.agent_id = by.and_then(|by| self.name_of(by.launch));
        event
    }

    pub(super) fn hires(&mut self, by: Who, hire: &'static Hire) {
        let agent = hire.role.to_lowercase();
        let task = in_the_tongue(hire.task);
        let mut input = json!({ "description": task, "subagent_type": agent });
        if let Some(name) = hire.name {
            input["name"] = name.into();
        }
        let output = json!({ "isAsync": true, "status": "async_launched", "agentId": hire.id });
        let launch = self
            .told_by(by, TraceKind::Subagent, task)
            .with_payload(TracePayload::Tool {
                tool: "Agent".to_owned(),
                input,
                output: Some(output.to_string()),
                status: ToolStatus::Completed,
            });
        let id = launch.id;
        self.hired.push((id, hire.id.to_owned()));
        self.crew.push(Member {
            launch: id,
            agent,
            name: hire.name,
            running: None,
        });
        self.publish(launch, 0);
    }

    fn known_to(&self, to: Who) -> (String, Option<EventId>) {
        let Some(member) = self.by(to) else {
            return ("main".to_owned(), None);
        };
        let name = member.name.map(str::to_owned);
        (name.unwrap_or(member.agent), Some(member.launch))
    }

    pub(super) fn writes(
        &mut self,
        (by, to): (Who, Who),
        (line, text): (&'static str, &'static str),
        wakes: bool,
    ) {
        let (name, member) = self.known_to(to);
        let letter = self
            .told_by(by, TraceKind::Letter, line)
            .with_payload(TracePayload::Letter {
                to: name,
                member,
                text: text.to_owned(),
                delivery: if wakes {
                    Delivery::Woke
                } else {
                    Delivery::Queued
                },
            });
        self.publish(letter, 0);
    }

    pub(super) fn goes_on(&mut self, who: Who) {
        let Some(by) = self.by(who).map(|by| by.launch) else {
            return;
        };
        let own = self.open.take_if(|card| card.parent_id == Some(by));
        let Some(mut card) = own else {
            return;
        };
        if let TracePayload::Permission {
            asked, decision, ..
        } = &mut card.payload
        {
            *asked = None;
            *decision = Some(PermissionDecision::AllowOnce);
        }
        self.publish(card, 0);
        self.session.agent_status = AgentStatus::Working;
        self.session.asks_for_nothing();
    }

    pub(super) fn hands_in(&mut self, at: usize, text: &'static str, tokens: u64) {
        self.goes_on(Who::Helper(at));
        let row = self.told_by(Who::Helper(at), TraceKind::Subagent, REPORTED);
        let agent = row.agent_id.clone();
        let report = row.with_payload(TracePayload::Report {
            agent,
            text: in_the_tongue(text.trim_end()).to_owned(),
            under: None,
            toll: Some(Toll {
                tokens,
                ..Toll::default()
            }),
        });
        self.publish(report, 0);
    }

    pub(super) fn fails(&mut self, at: usize, why: &'static str) {
        let fault = self
            .told_by(Who::Helper(at), TraceKind::Error, why)
            .with_payload(TracePayload::Text {
                text: why.to_owned(),
            });
        self.publish(fault, 0);
    }
}
