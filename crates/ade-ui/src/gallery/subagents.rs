use std::sync::Arc;

use ade_core::{
    AgentStatus, EventId, PermissionDecision, SessionId, Stage, Standing, Subagent, SubagentState,
    Timeline, TimelineItem, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, Stateful};

use super::components::{gallery_id, labelled};
use crate::session::crew::row::{Shown, face};
use crate::session::subagent::{nested, report, state_of};
use crate::tokens::{size, space, width};

const KIND: &str = "general-purpose";
const REPORT: &str = "`calc.py` has a `sub(a, b)` now.\n\n- `sub` returns `a - b`\n- two new tests, **all 9 pass**\n\n```python\ndef sub(a, b):\n    return a - b\n```\n\nNothing else was touched.";

struct Script {
    session: SessionId,
    base: DateTime<Utc>,
    next: u32,
    timeline: Timeline,
}

impl Script {
    fn new(cast: u32) -> Self {
        Self {
            session: SessionId::from_uuid(id_of(cast, 0).as_uuid()),
            base: DateTime::UNIX_EPOCH,
            next: cast * 100,
            timeline: Timeline::default(),
        }
    }

    fn tell(&mut self, by: Option<EventId>, after: i64, kind: TraceKind, said: Said) -> EventId {
        self.next += 1;
        let id = id_of(self.next, 1);
        let at = self.base + TimeDelta::seconds(after);
        let mut event = TraceEvent::new(self.session, Stage::Direct, KIND, kind, said.0)
            .with_id(id)
            .with_timestamps(at, Some(at))
            .with_payload(said.1);
        event.parent_id = by;
        self.timeline.apply(Arc::new(event));
        id
    }

    fn launch(&mut self, task: &str) -> EventId {
        let payload = TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: Default::default(),
            output: Some(r#"{"status":"async_launched"}"#.to_owned()),
            status: ToolStatus::Completed,
        };
        self.tell(None, 0, TraceKind::Subagent, Said(task.to_owned(), payload))
    }

    fn ran(&mut self, by: EventId, after: i64, command: &str) {
        let payload = TracePayload::Command {
            command: command.to_owned(),
            exit_code: Some(0),
            output: "9 passed".to_owned(),
        };
        let said = Said(command.to_owned(), payload);
        self.tell(Some(by), after, TraceKind::Command, said);
    }

    fn asks(&mut self, by: EventId, after: i64, decision: Option<PermissionDecision>) {
        let payload = TracePayload::Permission {
            request_id: "gallery".to_owned(),
            tool: "Bash".to_owned(),
            detail: "rm -r build".to_owned(),
            asked: None,
            decision,
            settled: None,
        };
        let said = Said("Bash".to_owned(), payload);
        self.tell(Some(by), after, TraceKind::Permission, said);
    }

    fn reports(&mut self, by: EventId, after: i64, summary: &str, text: &str) {
        let payload = TracePayload::Text {
            text: text.to_owned(),
        };
        let said = Said(summary.to_owned(), payload);
        self.tell(Some(by), after, TraceKind::Subagent, said);
    }
}

struct Said(String, TracePayload);

fn id_of(at: u32, part: u8) -> EventId {
    format!("00000000-0000-7000-8{part:03}-{at:012}")
        .parse()
        .unwrap_or_else(|_| EventId::new())
}

fn crew() -> Vec<Arc<Subagent>> {
    let mut script = Script::new(1);
    let done = script.launch("Add the sub function");
    script.ran(done, 9, "python -m pytest -q");
    script.reports(done, 64, "Subagent reported back", REPORT);
    let working = script.launch("Create the geometry module and its tests");
    script.asks(working, 15, Some(PermissionDecision::Deny));
    script.ran(working, 18, "uvx pytest -q test_geometry.py");
    let waiting = script.launch("Clean the build folder");
    script.asks(waiting, 20, None);
    let failed = script.launch("Read the design file");
    let why = "The file is private: ask its owner for access.";
    script.reports(failed, 12, "Agent \"Read the design file\" failed", why);
    let mut lost = Script::new(2);
    let left = lost.launch("Watch the logs of the staging server while the others work");
    lost.ran(left, 40, "tail -f server.log");
    lost.timeline.subagents_left();
    [script.timeline, lost.timeline]
        .iter()
        .flat_map(members)
        .collect()
}

fn members(timeline: &Timeline) -> Vec<Arc<Subagent>> {
    timeline
        .items()
        .iter()
        .filter_map(|item| match item {
            TimelineItem::Subagent(subagent) => Some(Arc::clone(subagent)),
            _ => None,
        })
        .collect()
}

fn line(id: ElementId, at: usize, member: &Subagent, cx: &App) -> Stateful<Div> {
    let shown = Shown {
        counts: true,
        ix: at,
        name: format!("Builder {}", at + 1),
        standing: match state_of(member, AgentStatus::Working) {
            SubagentState::Working => Standing::Works,
            SubagentState::Waiting => Standing::AsksYou,
            SubagentState::Done => Standing::Done,
            SubagentState::Failed => Standing::Failed,
            SubagentState::Stopped => Standing::Stopped,
            SubagentState::Left => Standing::Left,
        },
        worked: Some(TimeDelta::seconds(83)),
        root: std::path::PathBuf::new(),
    };
    face(id, member, &shown, None, cx)
}

fn stack(name: &str, members: &[Arc<Subagent>], cx: &App) -> Div {
    let lines = members.iter().enumerate();
    v_flex()
        .w_full()
        .children(lines.map(|(at, member)| line(gallery_id(name, at), at, member, cx)))
}

pub fn subagents(cx: &App) -> AnyElement {
    let members = crew();
    let unfolded = members.first().map(|member| {
        let head = line(gallery_id("subagent", "open"), 0, member, cx);
        let told = report(member, None, size::PLAN.px(), cx);
        v_flex()
            .w_full()
            .child(head)
            .child(nested().child(v_flex().flex_1().min_w_0().children(told)))
    });
    v_flex()
        .gap(space::S6)
        .child(labelled(
            "done, working after a denial, waits for you, failed, ended without a report",
            stack("subagent", &members, cx).w(width::CARD_SAMPLE),
            cx,
        ))
        .child(labelled(
            "in a narrow column",
            stack("subagent-narrow", &members, cx).w(width::COMPOSER_TIGHT),
            cx,
        ))
        .children(
            unfolded
                .map(|open| labelled("unfolded, with its report", open.w(width::CARD_SAMPLE), cx)),
        )
        .into_any_element()
}
