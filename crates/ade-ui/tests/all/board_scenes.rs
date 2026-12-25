use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use crate::support::board::{click, desk, says, sees};
use crate::support::{cockpit, frame, open_on, wait_until};
use ade_board::{BoardState, RunIs, RunState};
use ade_core::{EventBus, Scene, time};
use ade_mcp::Toolbox;
use ade_ui::board::BoardPage;
use ade_ui::cockpit::CenterView;
use ade_ui::{Shell, ids, stage};
use gpui_kit::base::test_support::texts;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

struct Set<'a> {
    shell: Entity<Shell>,
    page: Entity<BoardPage>,
    toolbox: Toolbox,
    cx: &'a mut VisualTestContext,
}

fn set(scene: Scene, cx: &mut TestAppContext) -> Set<'_> {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(1600.)));
    let toolbox = stage::toolbox_for(scene);
    let lent = toolbox.clone();
    cx.update(|_, cx| stage::set(scene, &shell, lent, &bus, cx));
    frame(cx);
    let page = shell.read_with(cx, |shell, _| shell.board().clone());
    Set {
        shell,
        page,
        toolbox,
        cx,
    }
}

impl Drop for Set<'_> {
    fn drop(&mut self) {
        self.toolbox.close_all();
    }
}

#[gpui_kit::test]
fn the_board_goes_on_real_time_with_three_devices_at_once(cx: &mut TestAppContext) {
    let set = set(Scene::Board, cx);
    let cx = &mut *set.cx;
    let view = cockpit(&set.shell, cx).read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(view, CenterView::Board);
    wait_until(cx, "the run its own thread tells of", |cx| {
        says(cx, "Add an expense on 6 lanes")
    });
    wait_until(cx, "three lanes at work", |cx| says(cx, "3 at once"));
    let mut pictured = HashSet::new();
    wait_until(cx, "their pictures or the end of the run", |cx| {
        set.page.read_with(cx, |page, cx| {
            let live = page.screens().filter(|it| it.read(cx).is_filled());
            pictured.extend(live.map(Entity::entity_id));
        });
        pictured.len() >= 3 || !says(cx, "at once")
    });
    let told = cx.update(|window, _| {
        let drawn = texts(window);
        let said: Vec<&str> = drawn.iter().map(|text| text.text()).collect();
        said.join(", ")
    });
    assert!(pictured.len() >= 3, "{} pictures: {told}", pictured.len());
}

#[gpui_kit::test]
fn the_report_of_the_scene_has_a_picture_and_a_film_that_plays(cx: &mut TestAppContext) {
    let set = set(Scene::BoardReport, cx);
    let cx = &mut *set.cx;
    wait_until(cx, "the report", |cx| {
        cx.update(|_, cx| {
            let stage = stage::current(cx).expect("a scene is set");
            stage.read(cx).is_ready(cx)
        })
    });
    assert!(says(cx, "Add an expense, 5 of 6 lanes passed"));
    assert!(says(cx, "Sign in, all 6 lanes passed"), "an earlier run");
    let film = set
        .page
        .read_with(cx, |page, _| page.films().next().cloned());
    let film = film.expect("one lane failed");
    let lane = (0..6)
        .find(|lane| sees(cx, ids::board_film(*lane)))
        .unwrap();
    click(cx, ids::board_film(lane));
    wait_until(cx, "the film to run", |cx| {
        film.read_with(cx, |film, _| film.is_running())
    });
    cx.executor().advance_clock(Duration::from_secs(60));
    frame(cx);
    assert!(
        !film.read_with(cx, |film, _| film.is_running()),
        "it ends on the still"
    );
}

#[gpui_kit::test]
fn a_scene_is_ready_when_the_window_shows_its_end_and_not_a_moment_before(cx: &mut TestAppContext) {
    let set = set(Scene::BoardReport, cx);
    let cx = &mut *set.cx;
    let is_ready = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let stage = stage::current(cx).expect("a scene is set");
            stage.read(cx).is_ready(cx)
        })
    };
    wait_until(cx, "the report", is_ready);
    let end = set.toolbox.board().state().borrow().clone();
    let mut run = RunState::clone(&end.runs[0]);
    run.is = RunIs::Going;
    let a_moment_before = Arc::new(BoardState {
        runs: vec![Arc::new(run)],
        ..BoardState::clone(&end)
    });

    let desk = desk(&set.shell, cx);
    desk.update(cx, |desk, cx| desk.receive(a_moment_before, cx));
    frame(cx);
    assert!(says(cx, "Add an expense, 5 of 6 lanes passed"));
    assert!(!says(cx, "Sign in, all 6 lanes passed"), "it still goes on");
    assert!(!is_ready(cx), "the window does not show the end yet");

    desk.update(cx, |desk, cx| desk.receive(end, cx));
    frame(cx);
    assert!(is_ready(cx));
    assert!(says(cx, "Sign in, all 6 lanes passed"));
}
