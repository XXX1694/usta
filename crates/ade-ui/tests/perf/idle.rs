use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent};
use ade_ui::Shell;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, Entity, Subscription, TestAppContext, VisualTestContext};

use super::{Frames, within_budget};
use crate::support::{feed, open, open_session, project, session};

const TICK: Duration = Duration::from_micros(16_667);
const SETTLE_TICKS: usize = 90;
const IDLE_TICKS: usize = 120;

struct Wakeups {
    count: Rc<Cell<usize>>,
    _watching: Vec<Subscription>,
}

fn tally<W: 'static>(entity: &Entity<W>, count: &Rc<Cell<usize>>, cx: &mut App) -> Subscription {
    let count = count.clone();
    cx.observe(entity, move |_, _| count.set(count.get() + 1))
}

fn watch(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Wakeups {
    let count = Rc::new(Cell::new(0));
    let (sidebar, center, panel, project) = shell.read_with(cx, |shell, _| {
        (
            shell.sidebar().clone(),
            shell.session().clone(),
            shell.panel().clone(),
            shell.project().clone(),
        )
    });
    let watching = cx.update(|_, cx| {
        vec![
            tally(shell, &count, cx),
            tally(&sidebar, &count, cx),
            tally(&center, &count, cx),
            tally(&panel, &count, cx),
            tally(&project, &count, cx),
        ]
    });
    Wakeups {
        count,
        _watching: watching,
    }
}

fn nudge(cx: &mut VisualTestContext) -> usize {
    cx.executor().advance_clock(TICK);
    cx.update(|window, cx| window.simulate_next_frame(cx))
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..SETTLE_TICKS {
        nudge(cx);
        cx.run_until_parked();
        cx.update(|window, cx| window.render_frame(cx));
    }
}

fn idle(name: &'static str, shell: &Entity<Shell>, cx: &mut VisualTestContext) -> (usize, usize) {
    settle(cx);
    let wakeups = watch(shell, cx);
    let mut frames = Frames::new(name);
    let mut requested = 0;
    for _ in 0..IDLE_TICKS {
        frames.frame(cx, |cx| requested += nudge(cx));
    }
    let woke = wakeups.count.get();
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
