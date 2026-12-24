#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, EventId, SubagentState, TaskSession, TimelineItem, ToolStatus,
    TraceEvent, TraceKind, TracePayload,
};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ElementId, Entity, Modifiers, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
    point, px, size,
};
use serde_json::json;

use support::wakeups::pass;
use support::{command, feed, frame, open, open_session, trace, world};

const AIR_UNDER_THE_LAST_ENTRY: f32 = 25.;
const ARRIVED: usize = 40;
const APART: &str = r#"{"isAsync":true,"status":"async_launched","agentId":"a1"}"#;

fn launch(session: &TaskSession, task: &str) -> TraceEvent {
    trace(session, TraceKind::Subagent, task)
        .with_payload(TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: json!({ "description": task, "subagent_type": "general-purpose" }),
            output: Some(APART.to_owned()),
            status: ToolStatus::Completed,
        })
        .finished()
}

fn by(agent: EventId, event: TraceEvent) -> TraceEvent {
    let mut event = event.with_parent(agent);
    event.agent = "general-purpose".to_owned();
    event
}

fn report(session: &TaskSession, agent: EventId, text: &str) -> TraceEvent {
    let said = trace(session, TraceKind::Subagent, "Subagent reported back");
    by(
        agent,
        said.with_payload(TracePayload::Text {
            text: text.to_owned(),
        })
        .finished(),
    )
}

fn note(session: &TaskSession, at: usize) -> TraceEvent {
    trace(session, TraceKind::Message, &format!("note {at}")).finished()
}

fn tell(shell: &Entity<Shell>, cx: &mut VisualTestContext, events: Vec<TraceEvent>) {
    let events = events
        .into_iter()
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect();
    feed(shell, cx, events);
    pass(ARRIVED, cx);
}

fn start(
    cx: &mut TestAppContext,
    status: AgentStatus,
) -> (Entity<Shell>, TaskSession, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, mut running, _, mut events) = world();
    running.agent_status = status;
    events.push(BusEvent::Session(Arc::new(running.clone())));
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, running.id);
    (shell, running, cx)
}

fn shows(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn span(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> (f32, f32) {
    let id = id.into();
    cx.update(|window, _| {
        let bounds = window.find(id).bounds();
        (f32::from(bounds.top()), f32::from(bounds.bottom()))
    })
}

fn click(cx: &mut VisualTestContext, id: impl Into<ElementId>) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    for _ in 0..12 {
        frame(cx);
        cx.executor().advance_clock(Duration::from_millis(40));
    }
    frame(cx);
}

fn rows(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> usize {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).row_count())
}

#[gpui_kit::test]
fn parallel_subagents_read_as_one_stack_and_not_as_a_log(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx, AgentStatus::Working);
    let (one, two) = (launch(&running, "Add sub"), launch(&running, "Add tests"));
    let (first, second) = (one.id, two.id);
    let mut events = vec![note(&running, 0), one, two];
    for at in 0..12 {
        let agent = if at % 2 == 0 { first } else { second };
        events.push(by(agent, command(&running, &format!("make {at}"))));
    }
    events.push(note(&running, 1));
    let hidden = events[3].id;
    tell(&shell, cx, events);

    assert_eq!(rows(&shell, cx), 4);
    assert!(shows(cx, ids::crew(first)), "one line for both");
    assert!(!shows(cx, ids::subagent(first)));
    assert!(!shows(cx, ids::subagent(second)));
    click(cx, ids::crew(first));
    let (above, below) = (
        span(cx, ids::subagent(first)),
        span(cx, ids::subagent(second)),
    );
    assert!((above.1 - below.0).abs() <= 1., "{above:?} {below:?}");
    assert_eq!(above.1 - above.0, below.1 - below.0);
    assert!(!shows(cx, ids::timeline_row(hidden)));
    assert!(!shows(cx, ids::subagent_steps(first)));

    let done = report(&running, first, "All done.");
    tell(&shell, cx, vec![done]);
    let still = span(cx, ids::subagent(second));
    assert_eq!(below, still, "a report does not move what follows it");
}

#[gpui_kit::test]
fn a_click_unfolds_the_steps_and_the_report_of_one_subagent(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx, AgentStatus::Working);
    let (one, two) = (launch(&running, "Add sub"), launch(&running, "Add tests"));
    let (first, second) = (one.id, two.id);
    let step = by(first, command(&running, "make"));
    let own = step.id;
    let long = "A line of the report that says something.\n\n".repeat(80);
    let back = report(&running, first, &long);
    let last = note(&running, 1);
    let after = last.id;
    tell(&shell, cx, vec![one, two, step, back, last]);

    click(cx, ids::crew(first));
    let folded = span(cx, ids::subagent(second));
    click(cx, ids::subagent(first));
    assert!(shows(cx, ids::timeline_row(own)));
    assert!(shows(cx, ids::subagent_report(first)));
    assert!(!shows(cx, ids::subagent_steps(second)));
    let page = span(cx, ids::subagent_page(first));
    assert!(page.1 - page.0 <= 400., "{page:?}");
    let steps = span(cx, ids::subagent_steps(first));
    let next = span(cx, ids::subagent(second));
    assert!(next.0 >= steps.1, "{steps:?} {next:?}");

    click(cx, ids::subagent(first));
    assert!(!shows(cx, ids::subagent_steps(first)));
    assert_eq!(span(cx, ids::subagent(second)), folded);
    assert!(shows(cx, ids::timeline_event(after)));
}

#[gpui_kit::test]
fn a_crew_opens_and_closes_in_place_and_turns_back_half_way(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx, AgentStatus::Working);
    let (one, two) = (launch(&running, "Add sub"), launch(&running, "Add tests"));
    let (lead, second) = (one.id, two.id);
    let after = note(&running, 1);
    let below = after.id;
    tell(&shell, cx, vec![one, two, after]);
    let head = span(cx, ids::crew(lead));
    let closed = span(cx, ids::timeline_event(below));

    cx.update(|window, cx| window.click(ids::crew(lead), cx));
    pass(6, cx);
    let half = span(cx, ids::timeline_event(below));
    assert!(half.0 > closed.0, "its frame grows");
    assert_eq!(span(cx, ids::crew(lead)).0, head.0, "its head stands");
    cx.update(|window, cx| window.click(ids::crew(lead), cx));
    pass(1, cx);
    let back = span(cx, ids::timeline_event(below));
    assert!((back.0 - half.0).abs() < 14., "{half:?} {back:?}");
    pass(ARRIVED, cx);
    assert_eq!(span(cx, ids::timeline_event(below)), closed);
    assert!(!shows(cx, ids::subagent(second)));

    cx.update(|_, cx| cx.set_reduce_motion(true));
    cx.update(|window, cx| window.click(ids::crew(lead), cx));
    frame(cx);
    let open = span(cx, ids::timeline_event(below));
    pass(ARRIVED, cx);
    assert_eq!(span(cx, ids::timeline_event(below)), open, "at once");
    assert!(shows(cx, ids::subagent(second)));
}

#[gpui_kit::test]
fn what_leads_to_an_agent_opens_its_crew(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx, AgentStatus::Working);
    let (one, two) = (launch(&running, "Add sub"), launch(&running, "Add tests"));
    let (lead, second) = (one.id, two.id);
    let step = by(second, command(&running, "make"));
    tell(&shell, cx, vec![one, two, step]);
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    assert!(!shows(cx, ids::subagent(second)));
    view.update(cx, |view, cx| assert!(view.go_to(second, cx)));
    pass(ARRIVED, cx);
    assert!(view.read_with(cx, |view, _| view.is_crew_open(lead)));
    assert!(shows(cx, ids::subagent_steps(second)));
}

fn at_the_end(cx: &mut VisualTestContext, last: EventId) -> bool {
    let list = span(cx, ids::SESSION_TIMELINE);
    let found = cx.update(|window, _| {
        window
            .try_find(ids::timeline_event(last))
            .map(|item| f32::from(item.bounds().bottom()))
    });
    found.is_some_and(|bottom| (list.1 - bottom).abs() <= AIR_UNDER_THE_LAST_ENTRY)
}

#[gpui_kit::test]
fn the_feed_keeps_to_its_end_while_a_subagent_above_works(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx, AgentStatus::Working);
    let sent = launch(&running, "Add sub");
    let agent = sent.id;
    let mut events = vec![sent];
    events.extend((0..40).map(|at| note(&running, at)));
    let last = events.last().unwrap().id;
    tell(&shell, cx, events);
    assert!(at_the_end(cx, last));

    for at in 0..6 {
        let step = by(agent, command(&running, &format!("make {at}")));
        tell(&shell, cx, vec![step]);
        assert!(at_the_end(cx, last), "step {at}");
        assert!(!shows(cx, ids::JUMP_TO_LATEST));
    }
    let back = report(&running, agent, "Done.");
    tell(&shell, cx, vec![back]);
    assert!(at_the_end(cx, last));

    let closing = note(&running, 41);
    let end = closing.id;
    tell(&shell, cx, vec![closing]);
    assert!(at_the_end(cx, end));
}

#[gpui_kit::test]
fn unfolding_holds_the_header_still_and_folding_goes_back_to_the_end(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx, AgentStatus::Working);
    let sent = launch(&running, "Add sub");
    let agent = sent.id;
    let mut events: Vec<TraceEvent> = (0..40).map(|at| note(&running, at)).collect();
    events.push(sent);
    let long = "A line of the report that says something.\n\n".repeat(80);
    events.push(report(&running, agent, &long));
    tell(&shell, cx, events);
    let folded = span(cx, ids::subagent(agent));

    click(cx, ids::subagent(agent));
    assert_eq!(span(cx, ids::subagent(agent)).0, folded.0);
    assert!(shows(cx, ids::JUMP_TO_LATEST), "there is more below");

    click(cx, ids::subagent(agent));
    assert_eq!(span(cx, ids::subagent(agent)), folded);
    assert!(!shows(cx, ids::JUMP_TO_LATEST));
    let closing = note(&running, 41);
    let end = closing.id;
    tell(&shell, cx, vec![closing]);
    assert!(at_the_end(cx, end), "the feed follows again");
}

#[gpui_kit::test]
fn a_card_of_a_folded_subagent_is_shown_in_the_main_flow(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx, AgentStatus::NeedsYou);
    let sent = launch(&running, "Add sub");
    let agent = sent.id;
    let ask =
        trace(&running, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: "r1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "make".to_owned(),
            asked: None,
            decision: None,
        });
    let ask = by(agent, ask);
    let card = ask.id;
    tell(&shell, cx, vec![sent, ask]);
    pass(ARRIVED, cx);
    cx.update(|window, _| {
        assert!(window.find(ids::permission_card(card)).visible());
        assert!(window.find(ids::permission_action(card, "task")).visible());
    });
    assert!(!shows(cx, ids::subagent_steps(agent)));
}

#[gpui_kit::test]
fn a_subagent_that_never_reported_ends_when_the_session_rests(cx: &mut TestAppContext) {
    let (shell, mut running, cx) = start(cx, AgentStatus::Working);
    let sent = launch(&running, "Add sub");
    let agent = sent.id;
    let step = by(agent, command(&running, "make"));
    tell(&shell, cx, vec![sent, step]);
    let id = running.id;
    let state = |cx: &mut VisualTestContext| {
        shell.read_with(cx, |shell, cx| {
            let cockpit = shell.cockpit().read(cx);
            let timeline = cockpit.state().timeline(id).unwrap();
            match &timeline.items()[0] {
                TimelineItem::Subagent(subagent) => subagent.state(),
                other => panic!("expected a subagent, got {other:?}"),
            }
        })
    };
    assert_eq!(state(cx), SubagentState::Working);
    running.agent_status = AgentStatus::Idle;
    running.touch();
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(running.clone()))],
    );
    assert_eq!(state(cx), SubagentState::Left);
}

#[gpui_kit::test]
fn a_trimmed_feed_keeps_a_working_subagent_on_one_row(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx, AgentStatus::Working);
    let sent = launch(&running, "Add sub");
    let agent = sent.id;
    tell(&shell, cx, vec![note(&running, 0), sent]);
    for round in 0..3 {
        let mut events: Vec<TraceEvent> = (0..600).map(|at| note(&running, at)).collect();
        events.push(by(agent, command(&running, &format!("make {round}"))));
        tell(&shell, cx, events);
        let (shown, kept, first) = shell.read_with(cx, |shell, cx| {
            let cockpit = shell.cockpit().read(cx);
            let timeline = cockpit.state().timeline(running.id).unwrap();
            let shown = shell.session().read(cx).row_count();
            (shown, timeline.len(), timeline.items()[0].key())
        });
        assert_eq!(shown, kept);
        assert_eq!(first == agent, round == 2, "round {round}");
    }

    let middle = cx.update(|window, _| window.find(ids::SESSION_TIMELINE).bounds().center());
    for _ in 0..200 {
        cx.simulate_event(ScrollEvent {
            position: middle,
            delta: ScrollDelta::Pixels(point(px(0.), px(600.))),
            modifiers: Modifiers::default(),
            ..Default::default()
        });
        frame(cx);
        if shows(cx, ids::subagent(agent)) {
            break;
        }
    }
    frame(cx);
    let list = span(cx, ids::SESSION_TIMELINE);
    let block = span(cx, ids::subagent(agent));
    assert!(block.0 >= list.0 && block.1 <= list.1, "{block:?} {list:?}");
}
