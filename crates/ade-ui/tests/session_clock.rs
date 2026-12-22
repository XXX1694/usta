#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, EventId, TaskSession, ToolStatus, TraceEvent, TraceKind, TracePayload,
    time,
};
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::json;

use support::pointer::bounds;
use support::wakeups::pass;
use support::{agent, feed, open, open_session, trace, world};

const SAID: &str = "The basket shows the right total now.";
const SETTLED: usize = 80;

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(
    status: AgentStatus,
    tell: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
    cx: &mut TestAppContext,
) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (_, mut session, _, mut events) = world();
    session.agent_status = status;
    events.push(BusEvent::Session(Arc::new(session.clone())));
    let said = trace(&session, TraceKind::Message, "Done")
        .with_payload(TracePayload::Text {
            text: SAID.to_owned(),
        })
        .finished();
    let told = std::iter::once(said).chain(tell(&session));
    events.extend(told.map(|event| BusEvent::Trace(Arc::new(event))));
    feed(&shell, cx, events);
    open_session(&shell, cx, session.id);
    pass(SETTLED, cx);
    Desk { shell, session, cx }
}

impl Desk<'_> {
    fn draws_after(&mut self, pause: Duration) -> bool {
        let panel = self
            .shell
            .read_with(self.cx, |shell, _| shell.panel().clone());
        panel.update(self.cx, |_, cx| cx.notify());
        self.cx.run_until_parked();
        assert!(!self.chat_was_drawn(), "the chat rests before the pause");
        self.cx.executor().advance_clock(pause);
        self.cx.run_until_parked();
        self.chat_was_drawn()
    }

    fn chat_was_drawn(&mut self) -> bool {
        self.cx.update(|window, _| {
            let drawn = texts(window);
            drawn.iter().any(|text| text.text().contains("basket"))
        })
    }

    fn shows(&mut self, step: EventId) -> bool {
        bounds(self.cx, ids::timeline_row(step)).is_some_and(|row| row.size.height > px(1.))
    }

    fn turns(&mut self, status: AgentStatus) {
        agent::status(&self.shell, self.session.id, status, self.cx);
        pass(SETTLED, self.cx);
    }
}

fn launch(of: &TaskSession) -> TraceEvent {
    trace(of, TraceKind::Subagent, "Add tests").with_payload(TracePayload::Tool {
        tool: "Agent".to_owned(),
        input: json!({ "description": "Add tests", "subagent_type": "general-purpose" }),
        output: None,
        status: ToolStatus::Running,
    })
}

fn running(of: &TaskSession, seconds_ago: i64) -> TraceEvent {
    let since = time::now() - chrono::Duration::seconds(seconds_ago);
    trace(of, TraceKind::Command, "cargo test")
        .with_payload(TracePayload::Tool {
            tool: "Bash".to_owned(),
            input: json!({ "command": "cargo test" }),
            output: None,
            status: ToolStatus::Running,
        })
        .with_timestamps(since, None)
}

fn stepping(status: AgentStatus, seconds_ago: i64, cx: &mut TestAppContext) -> (Desk<'_>, EventId) {
    let mut step = None;
    let desk = desk(
        status,
        |of| {
            let event = running(of, seconds_ago);
            step = Some(event.id);
            vec![event]
        },
        cx,
    );
    (desk, step.unwrap())
}

#[gpui_kit::test]
fn the_clock_of_a_subagent_goes_on_while_a_card_waits(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::NeedsYou, |of| vec![launch(of)], cx);
    assert!(desk.draws_after(Duration::from_millis(1_100)));
    assert!(desk.draws_after(Duration::from_millis(1_100)));
}

#[gpui_kit::test]
fn nothing_ticks_in_a_chat_at_rest(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Idle, |of| vec![launch(of)], cx);
    assert!(!desk.draws_after(Duration::from_secs(5)));
}

#[gpui_kit::test]
fn nothing_ticks_while_a_card_waits_and_nobody_works(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::NeedsYou, |_| Vec::new(), cx);
    assert!(!desk.draws_after(Duration::from_secs(5)));
}

#[gpui_kit::test]
fn a_step_that_has_just_begun_has_no_row_yet(cx: &mut TestAppContext) {
    let (mut desk, step) = stepping(AgentStatus::Working, 0, cx);
    assert!(!desk.shows(step));
}

#[gpui_kit::test]
fn a_step_that_takes_long_can_be_opened_while_it_runs(cx: &mut TestAppContext) {
    let (mut desk, step) = stepping(AgentStatus::Working, 30, cx);
    assert!(desk.shows(step));
}

#[gpui_kit::test]
fn a_running_step_is_shown_while_a_card_waits_and_stays(cx: &mut TestAppContext) {
    let (mut desk, step) = stepping(AgentStatus::Working, 0, cx);
    assert!(!desk.shows(step));
    desk.turns(AgentStatus::NeedsYou);
    assert!(desk.shows(step));
    desk.turns(AgentStatus::Working);
    assert!(desk.shows(step), "a row once seen does not go");
}
