use std::time::{Duration, Instant};

use ade_core::AgentStatus;
use gpui_kit::TestAppContext;

use super::review::{Review, review};
use super::{Frames, within_budget};
use crate::support::agent;
use crate::support::wakeups::{nudge, pass};

const SETTLE_TICKS: usize = 90;
const TICKS: usize = 300;
const NOTHING_DRAWN: Duration = Duration::from_micros(100);

fn ticks(name: &'static str, desk: &mut Review<'_>) -> Duration {
    pass(SETTLE_TICKS, desk.cx);
    let mut frames = Frames::new(name);
    for _ in 0..TICKS {
        let started = Instant::now();
        nudge(desk.cx);
        desk.cx.run_until_parked();
        frames.took.push(started.elapsed());
    }
    frames.took.retain(|took| *took > NOTHING_DRAWN);
    frames.report()
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn an_open_diff_beside_a_working_agent_is_drawn_once(cx: &mut TestAppContext) {
    let mut desk = review(cx);
    agent::status(&desk.shell, desk.session, AgentStatus::Working, desk.cx);
    let beside = ticks("working_agent_beside_40_changed_files", &mut desk);
    let cockpit = desk.cockpit.clone();
    cockpit.update(desk.cx, |cockpit, cx| cockpit.toggle_panel(cx));
    ticks("working_agent_without_a_panel", &mut desk);
    within_budget(beside, "an open diff beside a working agent");
}
