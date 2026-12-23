use ade_core::{EventBus, SUBAGENT_LEFT, Toll, TraceEvent, TraceKind, TracePayload};
use serde_json::Value;

use super::Live;
use crate::agent::Agent;
use crate::describe::shorten;
use crate::report::{Report, Used, reports_in};

const SUMMARY: usize = 120;
const REPORTED: &str = "Subagent reported back";

impl From<Used> for Toll {
    fn from(used: Used) -> Self {
        Self {
            tokens: used.tokens,
            tools: used.tools,
            milliseconds: used.milliseconds,
        }
    }
}

pub(super) fn used_by(response: &Value) -> Option<Used> {
    let number = |field: &str| response.get(field).and_then(Value::as_u64);
    Some(Used {
        tokens: number("totalTokens")?,
        tools: number("totalToolUseCount")
            .and_then(|count| u32::try_from(count).ok())
            .unwrap_or_default(),
        milliseconds: number("totalDurationMs").unwrap_or_default(),
    })
}

fn told(row: &TraceEvent) -> (String, Option<Toll>) {
    match &row.payload {
        TracePayload::Report { text, toll, .. } => (text.clone(), *toll),
        TracePayload::Text { text } => (text.clone(), None),
        _ => (String::new(), None),
    }
}

impl Live {
    fn row_of_a_report(&self, id: &str, text: String, toll: Option<Toll>) -> TraceEvent {
        let by = Agent::Sub(id.to_owned());
        self.trace_by(&by, TraceKind::Subagent, REPORTED)
            .with_payload(TracePayload::Report {
                agent: Some(id.to_owned()),
                text,
                under: self.roster.under(id),
                toll,
            })
            .finished()
    }

    pub(super) fn waits_for_its_own(&self, id: &str) -> bool {
        let by = Agent::Sub(id.to_owned());
        let mut own = self.roster.launched_by(&by);
        own.any(|child| self.crew.is_on_duty(child))
    }

    pub(super) fn left_without_a_word(&mut self, by: &Agent, bus: &EventBus) {
        let Agent::Sub(id) = by else {
            return;
        };
        if !self.crew.has_a_kind(id) || self.roster.round(id, None).handed_in.is_some() {
            return;
        }
        let mut row = self.row_of_a_report(id, String::new(), None);
        SUBAGENT_LEFT.clone_into(&mut row.summary);
        self.roster.round(id, None).handed_in = Some(row.clone());
        bus.publish_trace(row);
    }

    pub(super) fn hands_in(
        &mut self,
        by: &Agent,
        last: Option<&str>,
        worked: bool,
        bus: &EventBus,
    ) {
        let Agent::Sub(id) = by else {
            return;
        };
        let said = last.map(str::trim).unwrap_or_default();
        if said.is_empty() || !self.crew.has_a_kind(id) || self.waits_for_its_own(id) {
            return;
        }
        let known = self.roster.round(id, None).handed_in.clone();
        let known = known.filter(|_| !worked);
        let (before, toll) = known.as_ref().map(told).unwrap_or_default();
        if known.is_some() && before == said {
            return;
        }
        let mut row = self.row_of_a_report(id, said.to_owned(), toll);
        match known {
            Some(known) => row = row.with_id(known.id),
            None => self.roster.begins(id, None),
        }
        self.roster.round(id, None).handed_in = Some(row.clone());
        bus.publish_trace(row);
    }

    pub(super) fn teammate_rests(&mut self, by: &Agent, name: &str, bus: &EventBus) {
        let by = match (by, self.roster.found(name)) {
            (Agent::Main, Some(id)) => Agent::Sub(id.to_owned()),
            _ => by.clone(),
        };
        self.subagent_stopped(&by, bus);
        let Agent::Sub(id) = &by else {
            return;
        };
        if self.roster.round(id, None).handed_in.is_none() {
            let row = self.row_of_a_report(id, String::new(), None);
            self.roster.round(id, None).handed_in = Some(row.clone());
            bus.publish_trace(row);
        }
    }

    pub(super) fn came_back(&mut self, id: &str, response: &Value, said: &str, bus: &EventBus) {
        let under = self.roster.under(id);
        let toll = used_by(response).map(Toll::from);
        let handed_in = self.roster.round(id, None).handed_in.clone();
        if toll.is_none() && under.is_none() {
            return;
        }
        let mut row = self.row_of_a_report(id, said.trim().to_owned(), toll);
        if let Some(known) = handed_in {
            row = row
                .with_id(known.id)
                .with_timestamps(known.started_at, known.finished_at);
        }
        self.roster.round(id, None).handed_in = Some(row.clone());
        bus.publish_trace(row);
    }

    pub(super) fn takes_the_cost(&mut self, note: &str, bus: &EventBus) {
        for report in reports_in(note).unwrap_or_default() {
            let id = report.task.clone();
            if !report.is_final() || report.used.is_none() || !self.crew.knows(&id) {
                continue;
            }
            let round = self.roster.round(&id, report.call.as_deref());
            if round.handed_in.is_some() {
                let row = self.report_row(&Agent::Sub(id), report, false);
                bus.publish_trace(row);
            }
        }
    }

    pub(super) fn report_row(&mut self, by: &Agent, report: Report, late: bool) -> TraceEvent {
        let summary = shorten(&report.summary, SUMMARY);
        let is_final = report.is_final();
        let call = report.call.as_deref();
        let toll = report.used.map(Toll::from);
        let known = match by {
            Agent::Sub(id) if is_final => self.roster.told_of(id, call, late).handed_in.clone(),
            _ => None,
        };
        let said = known.as_ref().map(told);
        let keeps_its_words = match by {
            Agent::Sub(id) if is_final => self.roster.told_of(id, call, late).in_its_own_words,
            _ => false,
        };
        let text = match (&said, report.result) {
            (Some((said, _)), None) => said.clone(),
            (Some((said, _)), Some(_)) if keeps_its_words => said.clone(),
            (_, Some(result)) => result,
            (None, None) => report.summary.clone(),
        };
        let toll = toll.or(said.and_then(|(_, toll)| toll));
        let row = self.trace_by(by, TraceKind::Subagent, summary);
        let row = match (by, known, toll) {
            (Agent::Sub(id), Some(known), toll) => row
                .with_payload(TracePayload::Report {
                    agent: Some(id.clone()),
                    text,
                    under: self.roster.under(id),
                    toll,
                })
                .with_id(known.id)
                .with_timestamps(known.started_at, known.finished_at),
            (Agent::Sub(id), None, Some(toll)) => row
                .with_payload(TracePayload::Report {
                    agent: Some(id.clone()),
                    text,
                    under: self.roster.under(id),
                    toll: Some(toll),
                })
                .finished(),
            _ => row.with_payload(TracePayload::Text { text }).finished(),
        };
        if let Agent::Sub(id) = by
            && is_final
        {
            let round = self.roster.told_of(id, call, late);
            round.handed_in = Some(row.clone());
            round.in_its_own_words |= report.handed_back;
        }
        row
    }
}
