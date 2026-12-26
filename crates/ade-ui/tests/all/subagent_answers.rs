use std::sync::Arc;

use crate::support::agent::settle;
use crate::support::pointer::bounds;
use crate::support::wakeups::live_for;
use crate::support::{cockpit, command, feed, open, open_session, trace, world};
use ade_core::{
    BusEvent, EventId, PermissionDecision, TaskSession, ToolStatus, TraceEvent, TraceKind,
    TracePayload,
};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::json;
use std::time::Duration;

const ROW_STANDS: Duration = Duration::from_millis(2_100);

fn launch(of: &TaskSession, task: &str) -> TraceEvent {
    trace(of, TraceKind::Subagent, task)
        .with_payload(TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: json!({ "description": task, "subagent_type": "general-purpose" }),
            output: Some(r#"{"isAsync":true,"status":"async_launched","agentId":"a1"}"#.to_owned()),
            status: ToolStatus::Completed,
        })
        .finished()
}

fn by(agent: EventId, event: TraceEvent) -> TraceEvent {
    let mut event = event.with_parent(agent);
    event.agent = "general-purpose".to_owned();
    event
}

fn asks(of: &TaskSession, agent: EventId, decision: Option<PermissionDecision>) -> TraceEvent {
    by(
        agent,
        trace(of, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: format!("permission-{agent}"),
            tool: "Bash".to_owned(),
            detail: "python3 -m pytest".to_owned(),
            asked: None,
            decision,
            settled: None,
        }),
    )
}

fn note(of: &TaskSession, at: usize) -> TraceEvent {
    trace(of, TraceKind::Message, &format!("note {at}")).finished()
}

fn tell(shell: &Entity<Shell>, cx: &mut VisualTestContext, events: Vec<TraceEvent>) {
    let events = events
        .into_iter()
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect();
    feed(shell, cx, events);
    settle(cx);
}

fn start(cx: &mut TestAppContext) -> (Entity<Shell>, TaskSession, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, running.id);
    (shell, running, cx)
}

fn answer(asks: &TraceEvent, with: PermissionDecision) -> TraceEvent {
    let mut answered = asks.clone();
    if let TracePayload::Permission { decision, .. } = &mut answered.payload {
        *decision = Some(with);
    }
    answered.finished()
}

fn rows(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> usize {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).row_count())
}

#[gpui_kit::test]
fn an_answered_request_is_found_among_the_steps_of_its_subagent(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx);
    let sent = launch(&running, "Create the slug module");
    let block = sent.id;
    let request = asks(&running, block, None);
    let card = request.id;
    let said = note(&running, 1);
    let below = said.id;
    tell(
        &shell,
        cx,
        vec![note(&running, 0), sent, request.clone(), said],
    );
    assert!(bounds(cx, ids::permission_action(card, "allow")).is_some());
    assert_eq!(rows(&shell, cx), 4);

    tell(
        &shell,
        cx,
        vec![answer(&request, PermissionDecision::AllowOnce)],
    );

    assert_eq!(rows(&shell, cx), 3);
    assert!(bounds(cx, ids::permission_card(card)).is_none());
    live_for(ROW_STANDS, cx);
    settle(cx);
    assert!(bounds(cx, ids::subagent_denied(block)).is_none());
    let row = bounds(cx, ids::allowed_command(card)).expect("words are under it, so it stays");
    let (head, text) = (
        bounds(cx, ids::subagent(block)).unwrap(),
        bounds(cx, ids::timeline_event(below)).unwrap(),
    );
    let (over, under) = (row.top() - head.bottom(), text.top() - row.bottom());
    assert_eq!(over, under, "it stands in the middle");
    assert!(under > px(0.) && under < px(24.), "no hole is left");

    cx.update(|window, cx| window.click(ids::subagent(block), cx));
    settle(cx);
    let steps = bounds(cx, ids::subagent_steps(block)).unwrap();
    let row = bounds(cx, ids::permission_card(card)).unwrap();
    assert!(row.top() >= steps.top() && row.bottom() <= steps.bottom());
}

#[gpui_kit::test]
fn an_answered_card_folds_where_it_stood(cx: &mut TestAppContext) {
    for is_still in [false, true] {
        let (shell, running, cx) = start(cx);
        cx.update(|_, cx| cx.set_reduce_motion(is_still));
        let sent = launch(&running, "Create the slug module");
        let request = asks(&running, sent.id, None);
        let (block, said) = (sent.id, note(&running, 1));
        let below = said.id;
        tell(&shell, cx, vec![sent, request.clone(), said]);
        let answered = answer(&request, PermissionDecision::AllowOnce);
        feed(&shell, cx, vec![BusEvent::Trace(Arc::new(answered))]);
        let hole = |cx: &mut VisualTestContext| {
            let head = bounds(cx, ids::subagent(block)).unwrap();
            let row = bounds(cx, ids::allowed_command(request.id));
            let text = bounds(cx, ids::timeline_event(below)).unwrap();
            let row = row.map_or(px(0.), |row| row.size.height);
            text.top() - head.bottom() - row
        };
        let at_first = hole(cx);
        assert_eq!(at_first > px(60.), !is_still, "{at_first:?}");
        live_for(ROW_STANDS, cx);
        settle(cx);
        let two_gaps = px(26.);
        assert_eq!(hole(cx), two_gaps, "one over the row and one under it");
    }
}

#[gpui_kit::test]
fn a_block_says_that_something_was_denied(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx);
    let sent = launch(&running, "Create the slug module");
    let block = sent.id;
    let request = asks(&running, block, None);
    tell(&shell, cx, vec![sent, request.clone()]);
    assert!(bounds(cx, ids::subagent_denied(block)).is_none());
    tell(&shell, cx, vec![answer(&request, PermissionDecision::Deny)]);
    let head = bounds(cx, ids::subagent(block)).unwrap();
    let word = bounds(cx, ids::subagent_denied(block)).expect("the block says it");
    assert!(word.left() > head.left() && word.right() < head.right());
    let row = bounds(cx, ids::decided(request.id)).expect("the refusal stays in the feed");
    assert!(row.top() >= head.bottom());
    assert_eq!(rows(&shell, cx), 2);
}

#[gpui_kit::test]
fn the_list_stays_in_step_while_answers_leave_the_main_flow(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx);
    let crew: Vec<TraceEvent> = (0..4)
        .map(|at| launch(&running, &format!("Task {at}")))
        .collect();
    let requests: Vec<TraceEvent> = crew
        .iter()
        .map(|sent| asks(&running, sent.id, None))
        .collect();
    let mut events = crew;
    for (at, request) in requests.iter().enumerate() {
        events.extend([note(&running, at), request.clone()]);
    }
    tell(&shell, cx, events);
    let view = cockpit(&shell, cx);
    let mut at = 10;
    for order in [[2, 0], [3, 1]] {
        let mut batch = Vec::new();
        for next in order {
            at += 1;
            batch.push(note(&running, at));
            batch.push(answer(&requests[next], PermissionDecision::AllowOnce));
            batch.push(command(&running, &format!("make {at}")));
        }
        tell(&shell, cx, batch);
        let kept = view.read_with(cx, |view, _| {
            view.state().timeline(running.id).unwrap().len()
        });
        assert_eq!(rows(&shell, cx), kept);
        let last = view.read_with(cx, |view, _| {
            let items = view.state().timeline(running.id).unwrap().items();
            items.last().unwrap().key()
        });
        assert!(bounds(cx, ids::timeline_row(last)).is_some());
        assert!(
            bounds(cx, ids::JUMP_TO_LATEST).is_none(),
            "it still follows"
        );
    }
    for request in &requests {
        assert!(bounds(cx, ids::permission_card(request.id)).is_none());
    }
}

#[gpui_kit::test]
fn a_reader_who_scrolled_up_is_not_moved_by_an_answer(cx: &mut TestAppContext) {
    let (shell, running, cx) = start(cx);
    let sent = launch(&running, "Create the slug module");
    let request = asks(&running, sent.id, None);
    let mut events: Vec<TraceEvent> = (0..60).map(|at| note(&running, at)).collect();
    events.push(sent);
    events.push(request.clone());
    let ids: Vec<EventId> = events[..60].iter().map(|event| event.id).collect();
    tell(&shell, cx, events);
    cx.update(|window, cx| {
        window.scroll(
            ids::SESSION_TIMELINE,
            gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(1_200.))),
            cx,
        );
    });
    settle(cx);
    let seen = |cx: &mut VisualTestContext| {
        ids.iter()
            .filter_map(|id| Some((*id, bounds(cx, ids::timeline_event(*id))?.top())))
            .collect::<Vec<_>>()
    };
    let before = seen(cx);
    assert!(!before.is_empty());
    tell(
        &shell,
        cx,
        vec![answer(&request, PermissionDecision::AllowOnce)],
    );
    let after = seen(cx);
    let same = before.iter().filter(|spot| after.contains(spot)).count();
    assert!(same > 5, "{same} of {} stayed", before.len());
}
