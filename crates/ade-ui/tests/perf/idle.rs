use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent};
use ade_ui::Shell;
use ade_ui::desk::{self, Behind, StandIn};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use super::{Frames, within_budget};
use crate::support::wakeups::{TICK, nudge, pass, watch};
use crate::support::{feed, open, open_session, project, session};

const SETTLE_TICKS: usize = 90;
const IDLE_TICKS: usize = 120;

fn settle(cx: &mut VisualTestContext) {
    pass(SETTLE_TICKS, cx);
}

fn idle(name: &'static str, shell: &Entity<Shell>, cx: &mut VisualTestContext) -> (usize, usize) {
    settle(cx);
    let wakeups = watch(shell, cx);
    let mut frames = Frames::new(name);
    let mut requested = 0;
    for _ in 0..IDLE_TICKS {
        frames.frame(cx, |cx| requested += nudge(cx));
    }
    let woke = wakeups.count();
    println!(
        "PERF {name} ticks={IDLE_TICKS} view_wakeups={woke} frames_requested={requested} seconds={:.1}",
        TICK.as_secs_f64() * IDLE_TICKS as f64
    );
    within_budget(frames.report(), name);
    (woke, requested)
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn an_idle_window_without_agents_asks_for_no_frames(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let resting = session(&harbor, "Currency picker", AgentStatus::Idle);
    let ready = session(&harbor, "Biometric unlock", AgentStatus::ReadyForReview);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(resting.clone())),
            BusEvent::Session(Arc::new(ready)),
        ],
    );
    let (woke, requested) = idle("idle_home_without_agents", &shell, cx);
    open_session(&shell, cx, resting.id);
    let (woke_open, requested_open) = idle("idle_session_without_agents", &shell, cx);
    assert_eq!(
        (woke, requested, woke_open, requested_open),
        (0, 0, 0, 0),
        "nothing moves, so nothing may be drawn"
    );
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn an_idle_window_with_one_working_agent_draws_only_its_pulse(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Biometric unlock", AgentStatus::Working);
    let resting = session(&harbor, "Currency picker", AgentStatus::Idle);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(busy.clone())),
            BusEvent::Session(Arc::new(resting)),
        ],
    );
    idle("idle_home_one_working_agent", &shell, cx);
    open_session(&shell, cx, busy.id);
    idle("idle_session_one_working_agent", &shell, cx);
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_glass_window_asks_for_no_more_frames_than_an_opaque_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Biometric unlock", AgentStatus::Working);
    let resting = session(&harbor, "Currency picker", AgentStatus::Idle);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(busy.clone())),
            BusEvent::Session(Arc::new(resting.clone())),
        ],
    );
    let glass = |cx: &mut VisualTestContext, behind: Behind| {
        cx.update(|_, cx| desk::change(cx, |desk| desk.behind = behind));
    };
    open_session(&shell, cx, resting.id);
    let opaque_at_rest = idle("glass_off_session_at_rest", &shell, cx);
    glass(cx, Behind::Shown(StandIn::Picture));
    let glass_at_rest = idle("glass_on_session_at_rest", &shell, cx);
    assert_eq!(
        opaque_at_rest,
        (0, 0),
        "nothing moves, so nothing may be drawn"
    );
    assert_eq!(
        glass_at_rest,
        (0, 0),
        "glass that stands still is not drawn again"
    );
    glass(cx, Behind::Nothing);
    open_session(&shell, cx, busy.id);
    let opaque_at_work = idle("glass_off_session_one_working_agent", &shell, cx);
    glass(cx, Behind::Shown(StandIn::Picture));
    let glass_at_work = idle("glass_on_session_one_working_agent", &shell, cx);
    assert_eq!(
        glass_at_work.1, opaque_at_work.1,
        "the pulse asks for its frames, glass for none"
    );
}
