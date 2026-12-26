use std::sync::Arc;
use std::time::Duration;

use ade_core::forge::{Followed, Outcome, Pr, PrState};
use ade_core::goal::GoalEnd;
use ade_core::{AgentStatus, BusEvent, GateStatus, TaskSession, TraceKind, TracePayload, time};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::forge::pr_42;
use crate::support::pointer::bounds;
use crate::support::wakeups::{UNTIL_IT_STANDS, let_the_toolkit_rest, live_for, pass};
use crate::support::{feed, frame, open, open_session, project, session, trace};

const THE_WING: Duration = Duration::from_millis(1_300);

fn desk(cx: &mut TestAppContext) -> (Entity<Shell>, TaskSession, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let ready = session(&harbor, "Coupons", AgentStatus::ReadyForReview);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(ready.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, ready.id);
    (shell, ready, cx)
}

fn ran(shell: &Entity<Shell>, of: &TaskSession, status: GateStatus, cx: &mut VisualTestContext) {
    let gate = TracePayload::Gate {
        check: "tests".to_owned(),
        command: "cargo test".to_owned(),
        status,
        output: String::new(),
        ended: None,
    };
    let row = trace(of, TraceKind::GateCheck, "tests").with_payload(gate);
    feed(shell, cx, vec![BusEvent::Trace(Arc::new(row.finished()))]);
    frame(cx);
}

fn won(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|window, _| {
        let line = window.try_find(ids::SESSION_WON)?;
        line.label().map(ToString::to_string)
    })
}

#[gpui_kit::test]
fn a_red_check_that_turns_green_is_told_once_and_moves_nothing(cx: &mut TestAppContext) {
    let (shell, ready, cx) = desk(cx);
    cx.update(|window, _| window.activate_window());
    ran(&shell, &ready, GateStatus::Failed, cx);
    assert_eq!(won(cx), None);
    ran(&shell, &ready, GateStatus::Passed, cx);
    assert_eq!(won(cx).as_deref(), Some("Checks pass again"));
    let place = bounds(cx, ids::COMPOSER).unwrap();
    live_for(THE_WING / 2, cx);
    assert_eq!(bounds(cx, ids::COMPOSER), Some(place));
    live_for(THE_WING, cx);
    assert_eq!(bounds(cx, ids::COMPOSER), Some(place));
    assert_eq!(won(cx).as_deref(), Some("Checks pass again"));
    pass(UNTIL_IT_STANDS, cx);
    let_the_toolkit_rest(cx);
    assert_eq!(pass(30, cx), 0, "the wing is folded and asks for nothing");

    let text = "Now the receipts".to_owned();
    let asked = trace(&ready, TraceKind::Prompt, &text).with_payload(TracePayload::Text { text });
    feed(
        &shell,
        cx,
        vec![BusEvent::Trace(Arc::new(asked.finished()))],
    );
    frame(cx);
    assert_eq!(won(cx), None, "the next turn has its own words");
}

#[gpui_kit::test]
fn a_victory_waits_until_somebody_looks(cx: &mut TestAppContext) {
    let (shell, ready, cx) = desk(cx);
    cx.update(|window, _| window.activate_window());
    cx.deactivate_window();
    ran(&shell, &ready, GateStatus::Failed, cx);
    ran(&shell, &ready, GateStatus::Passed, cx);
    assert_eq!(won(cx), None, "nobody looks");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    frame(cx);
    assert_eq!(won(cx).as_deref(), Some("Checks pass again"));
}

#[gpui_kit::test]
fn a_merged_pr_is_a_victory_told_once_until_the_next_turn(cx: &mut TestAppContext) {
    let (shell, ready, cx) = desk(cx);
    cx.update(|window, _| window.activate_window());
    ran(&shell, &ready, GateStatus::Failed, cx);
    ran(&shell, &ready, GateStatus::Passed, cx);
    let merged = Pr {
        state: PrState::Merged,
        changed_at: time::now(),
        ..pr_42(&[("test", Outcome::Passed)])
    };
    let mut followed = Followed::found(&merged.id, "feature/splits");
    followed.seen = Some(merged);
    let told = |followed: &Followed| BusEvent::Forge(ready.id, Some(Arc::new(followed.clone())));
    feed(&shell, cx, vec![told(&followed)]);
    frame(cx);
    assert_eq!(won(cx).as_deref(), Some("PR 42 merged"));
    live_for(THE_WING, cx);
    pass(UNTIL_IT_STANDS, cx);
    let_the_toolkit_rest(cx);
    feed(&shell, cx, vec![told(&followed)]);
    frame(cx);
    assert_eq!(pass(30, cx), 0, "the same news opens no second wing");

    if let Some(seen) = &mut followed.seen {
        seen.changed_at -= chrono::Duration::minutes(20);
    }
    let text = "Now the receipts".to_owned();
    let asked = trace(&ready, TraceKind::Prompt, &text).with_payload(TracePayload::Text { text });
    feed(
        &shell,
        cx,
        vec![told(&followed), BusEvent::Trace(Arc::new(asked.finished()))],
    );
    frame(cx);
    assert_eq!(won(cx), None, "the next turn has its own words");
}

fn ends_its_goal(ready: &TaskSession, end: GoalEnd) -> BusEvent {
    let mut ended = ready.clone();
    ended.goal_end = Some(end);
    ended.touch();
    BusEvent::Session(Arc::new(ended))
}

#[gpui_kit::test]
fn a_goal_that_is_reached_is_a_victory_told_once_until_the_next_turn(cx: &mut TestAppContext) {
    let (shell, ready, cx) = desk(cx);
    cx.update(|window, _| window.activate_window());
    let reached = GoalEnd {
        at: time::now(),
        took_seconds: Some(8),
        is_reached: true,
    };
    let long_ago = GoalEnd {
        at: time::now() - chrono::Duration::hours(1),
        ..reached
    };
    feed(&shell, cx, vec![ends_its_goal(&ready, long_ago)]);
    frame(cx);
    assert_eq!(won(cx), None, "it is no news any more");
    let at_its_limit = GoalEnd {
        is_reached: false,
        ..reached
    };
    feed(&shell, cx, vec![ends_its_goal(&ready, at_its_limit)]);
    frame(cx);
    assert_eq!(won(cx), None, "the work may be unfinished");

    feed(&shell, cx, vec![ends_its_goal(&ready, reached)]);
    frame(cx);
    assert_eq!(won(cx).as_deref(), Some("Goal reached, 8s"));
    live_for(THE_WING, cx);
    pass(UNTIL_IT_STANDS, cx);
    let_the_toolkit_rest(cx);
    feed(&shell, cx, vec![ends_its_goal(&ready, reached)]);
    frame(cx);
    assert_eq!(pass(30, cx), 0, "the same news opens no second wing");

    let text = "Now the receipts".to_owned();
    let asked = trace(&ready, TraceKind::Prompt, &text).with_payload(TracePayload::Text { text });
    feed(
        &shell,
        cx,
        vec![BusEvent::Trace(Arc::new(asked.finished()))],
    );
    frame(cx);
    assert_eq!(won(cx), None, "the next turn has its own words");
}
