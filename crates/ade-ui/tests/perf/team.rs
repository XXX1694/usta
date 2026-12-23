use std::time::Duration;

use ade_core::{EventBus, Scene, time};
use ade_ui::team::TeamView;
use ade_ui::{Shell, ids, stage};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use super::{FRAMES, Frames, within_budget};
use crate::support::open_on;
use crate::support::wakeups::{pass, watch};

const BEAT: Duration = Duration::from_millis(40);
const SETTLE_TICKS: usize = 90;

fn crowd(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.update(|_, cx| {
        let toolbox = stage::scene_toolbox();
        stage::set(Scene::TeamCrowd, &shell, toolbox, &bus, cx);
    });
    cx.run_until_parked();
    pass(SETTLE_TICKS, cx);
    (shell, cx)
}

fn team_of(shell: &Entity<Shell>, cx: &VisualTestContext) -> Entity<TeamView> {
    shell.read_with(cx, |shell, cx| shell.panel().read(cx).team().clone())
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn fifteen_agents_at_work_are_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, cx) = crowd(cx);
    let team = team_of(&shell, cx);
    assert_eq!(team.read_with(cx, TeamView::at_a_glance), (6, false));
    let woke = watch(&shell, cx);
    let mut frames = Frames::new("team_15_agents_a_beat");
    for _ in 0..FRAMES {
        frames.frame(cx, |cx| cx.executor().advance_clock(BEAT));
    }
    println!("PERF team_15_agents view_wakeups={}", woke.count());
    within_budget(frames.report(), "a team of fifteen at work");
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_replay_of_fifteen_agents_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, cx) = crowd(cx);
    let team = team_of(&shell, cx);
    cx.update(|window, cx| window.click(ids::TEAM_REPLAY, cx));
    assert!(team.read_with(cx, |team, _| team.is_a_replay()));
    let mut frames = Frames::new("team_15_agents_replay");
    for _ in 0..FRAMES {
        frames.frame(cx, |cx| {
            cx.executor().advance_clock(Duration::from_micros(16_667));
        });
    }
    within_budget(frames.report(), "a replay of fifteen agents");
}
