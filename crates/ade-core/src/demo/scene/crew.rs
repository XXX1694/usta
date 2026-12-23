use chrono::TimeDelta;
use serde_json::json;

use super::beat::{Ending, Helper};
use super::cast;
use super::teller::{BETWEEN, Member, Teller};
use crate::ids::EventId;
use crate::trace::{ToolStatus, TraceKind, TracePayload};

const REPORTED: &str = "Subagent reported back";
const LAUNCHED: &str = r#"{"isAsync":true,"status":"async_launched"}"#;
const CHECKS: &str = "Gate";

impl Teller {
    pub(super) fn send(&mut self, helpers: &'static [Helper]) {
        self.crew.clear();
        let longest = helpers
            .iter()
            .filter(|helper| !matches!(helper.ending, Ending::Reported(_)))
            .map(|helper| helper.seconds)
            .max();
        if let Some(longest) = longest {
            self.at = self.now - TimeDelta::seconds(i64::from(longest));
        }
        let began = self.at;
        let starts = |helper: &Helper, now| match helper.ending {
            Ending::Reported(_) => began,
            _ => now - TimeDelta::seconds(i64::from(helper.seconds)),
        };
        let launched: Vec<EventId> = helpers
            .iter()
            .map(|helper| {
                self.at = starts(helper, self.now);
                self.launch(helper.role, helper.task)
            })
            .collect();
        let mut latest = began;
        for (helper, launch) in helpers.iter().zip(launched) {
            self.at = starts(helper, self.now);
            let ends = self.at + TimeDelta::seconds(i64::from(helper.seconds));
            let agent = helper.role.to_lowercase();
            for step in helper.steps {
                self.step(step, Some((launch, &agent)));
            }
            let mut member = Member {
                launch,
                agent,
                name: None,
                running: None,
            };
            match &helper.ending {
                Ending::Reported(text) => {
                    self.at = ends;
                    self.report(launch, &member.agent, text);
                }
                Ending::Doing(step) => {
                    let by = Some((launch, member.agent.as_str()));
                    if let Some(event) = self.drawn(step, by, false) {
                        self.show(event.clone());
                        member.running = Some((event, *step));
                    }
                }
                Ending::Asking(request) => self.request(request, Some(&member)),
            }
            self.crew.push(member);
            latest = latest.max(self.at);
        }
        self.at = latest;
    }

    pub(super) fn begin(&mut self, role: &'static str, text: &'static str) {
        self.end(None);
        if role == CHECKS || role.eq_ignore_ascii_case(self.main) {
            return;
        }
        let launch = self.launch(role, text);
        self.duty = Some(Member {
            launch,
            agent: role.to_lowercase(),
            name: None,
            running: None,
        });
    }

    pub(super) fn end(&mut self, text: Option<&'static str>) {
        if let Some(duty) = self.duty.take() {
            let text = text.map_or_else(|| "Done.".to_owned(), cast::sentence);
            self.report(duty.launch, &duty.agent, &text);
        }
    }

    pub(super) fn launch(&mut self, role: &str, text: &str) -> EventId {
        let task = cast::capitalized(text);
        let launch = self
            .event(self.main, TraceKind::Subagent, task.clone())
            .with_payload(TracePayload::Tool {
                tool: "Agent".to_owned(),
                input: json!({ "description": task, "subagent_type": role.to_lowercase() }),
                output: Some(LAUNCHED.to_owned()),
                status: ToolStatus::Completed,
            });
        let id = launch.id;
        self.publish(launch, 0);
        self.hire(id, role.to_lowercase());
        id
    }

    fn hire(&mut self, launch: EventId, role: String) {
        let of_the_role = |(_, name): &&(EventId, String)| {
            name.split_once('-').map_or(name.as_str(), |(role, _)| role) == role
        };
        let name = match self.hired.iter().filter(of_the_role).count() {
            0 => role,
            others => format!("{role}-{}", others + 1),
        };
        self.hired.push((launch, name));
    }

    pub(super) fn name_of(&self, launch: EventId) -> Option<String> {
        let found = self.hired.iter().find(|(id, _)| *id == launch);
        found.map(|(_, name)| name.clone())
    }

    pub(super) fn report(&mut self, launch: EventId, agent: &str, text: &str) {
        let report = self
            .event(agent, TraceKind::Subagent, REPORTED)
            .with_parent(launch)
            .with_payload(TracePayload::Text {
                text: text.trim_end().to_owned(),
            });
        self.publish(report, 0);
        self.pass(BETWEEN);
    }
}
