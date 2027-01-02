use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use crate::support::board::{click, desk, says, sees};
use crate::support::{cockpit, frame, open_on, wait_until};
use ade_board::{BoardState, RunIs, RunState};
use ade_core::{EventBus, Scene, time};
use ade_devices::Beats;
use ade_mcp::{DemoMachine, Toolbox};
use ade_ui::board::BoardPage;
use ade_ui::cockpit::CenterView;
use ade_ui::{Shell, ids, stage};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

const A_LOOK: Duration = Duration::from_millis(240);
const A_BEAT: Duration = Duration::from_millis(17);
const A_BREATH: Duration = Duration::from_millis(1);

struct Set<'a> {
    shell: Entity<Shell>,
    page: Entity<BoardPage>,
    toolbox: Toolbox,
    beats: Beats,
    cx: &'a mut VisualTestContext,
}

fn set(scene: Scene, cx: &mut TestAppContext) -> Set<'_> {
    set_on(scene, stage::toolbox_for(scene), Beats::default(), cx)
}

fn three_devices(beats: &Beats) -> Toolbox {
    let company = DemoMachine::with_company(beats.clone());
    let home = std::env::temp_dir().join("usta-three-devices");
    Toolbox::on(EventBus::new(16), &home, Arc::new(company))
}

fn set_on(scene: Scene, toolbox: Toolbox, beats: Beats, cx: &mut TestAppContext) -> Set<'_> {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(1600.)));
    let lent = toolbox.clone();
    cx.update(|_, cx| stage::set(scene, &shell, lent, &bus, cx));
    frame(cx);
    let page = shell.read_with(cx, |shell, _| shell.board().clone());
    Set {
        shell,
        page,
        toolbox,
        beats,
        cx,
    }
}

impl Drop for Set<'_> {
    fn drop(&mut self) {
        self.beats.end();
        self.toolbox.close_all();
    }
}

#[gpui_kit::test]
fn the_board_shows_three_devices_at_once_each_with_its_picture(cx: &mut TestAppContext) {
    let beats = Beats::by_hand().with_looks_of(A_LOOK);
    let set = set_on(Scene::Board, three_devices(&beats), beats.clone(), cx);
    let cx = &mut *set.cx;
    let view = cockpit(&set.shell, cx).read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(view, CenterView::Board);
    wait_until(cx, "the run its own thread tells of", |cx| {
        beats.advance(A_BREATH);
        says(cx, "Add an expense on 6 lanes")
    });
    let mut pictured = HashSet::new();
    let mut were_at_once = false;
    wait_until(cx, "three lanes at work, each with its picture", |cx| {
        were_at_once |= says(cx, "3 at once");
        let awaits_a_picture = set.page.read_with(cx, |page, cx| {
            let (filled, empty): (Vec<_>, Vec<_>) =
                page.screens().partition(|it| it.read(cx).is_filled());
            pictured.extend(filled.into_iter().map(Entity::entity_id));
            !empty.is_empty()
        });
        beats.advance(if awaits_a_picture { A_BREATH } else { A_BEAT });
        were_at_once && pictured.len() >= 3
    });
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
    assert!(says(
        cx,
        "Add an expense, 5\u{a0}of\u{a0}6\u{a0}lanes passed"
    ));
    assert!(
        says(cx, "Sign in, all\u{a0}6\u{a0}lanes passed"),
        "an earlier run"
    );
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
    assert!(says(
        cx,
        "Add an expense, 5\u{a0}of\u{a0}6\u{a0}lanes passed"
    ));
    assert!(
        !says(cx, "Sign in, all\u{a0}6\u{a0}lanes passed"),
        "it still goes on"
    );
    assert!(!is_ready(cx), "the window does not show the end yet");

    desk.update(cx, |desk, cx| desk.receive(end, cx));
    frame(cx);
    assert!(is_ready(cx));
    assert!(says(cx, "Sign in, all\u{a0}6\u{a0}lanes passed"));
}
