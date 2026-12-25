use ade_core::{EventBus, Scene, TextSize, time};
use ade_ui::{ids, stage, text_size};
use ade_words::{Tongue, here};
use gpui_kit::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::agent::settle;
use crate::support::pointer::bounds;
use crate::support::{frame, open_on};

const TONGUES: [Tongue; 2] = [Tongue::English, Tongue::Russian];
const WINDOWS: [(f32, f32); 3] = [(880., 640.), (1_000., 700.), (1_440., 900.)];

fn in_every_window(
    scene: Scene,
    cx: &mut TestAppContext,
    look_at: impl Fn(&str, Pixels, &mut VisualTestContext),
) {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.update(|_, cx| {
        let toolbox = stage::scene_toolbox();
        stage::set(scene, &shell, toolbox, &bus, cx);
    });
    frame(cx);
    for tongue in TONGUES {
        let _here = here(tongue);
        for percent in [100, 110, 120, 130] {
            cx.update(|window, cx| {
                text_size::follow(TextSize::nearest(percent), cx);
                window.refresh();
            });
            for (wide, high) in WINDOWS {
                cx.simulate_resize(size(px(wide), px(high)));
                settle(cx);
                settle(cx);
                let told = format!("{tongue:?}, {percent} %, {wide}x{high}");
                look_at(&told, px(wide), cx);
            }
        }
    }
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}

fn there(cx: &mut VisualTestContext, id: &'static str, told: &str) -> Bounds<Pixels> {
    bounds(cx, id).unwrap_or_else(|| panic!("{told}: {id} is not drawn"))
}

#[gpui_kit::test]
fn the_tabs_and_the_buttons_of_the_changes_stay_in_the_window(cx: &mut TestAppContext) {
    in_every_window(Scene::Chat, cx, |told, edge, cx| {
        let tabs = there(cx, ids::PANEL_TABS, told);
        assert!(tabs.right() <= edge, "{told}: tabs {tabs:?}");
        let commit = there(cx, ids::CHANGES_COMMIT, told);
        assert!(commit.right() <= edge, "{told}: commit {commit:?}");
        let branch = there(cx, ids::CHANGES_BRANCH, told);
        assert!(!branch.intersects(&commit), "{told}: {branch:?} {commit:?}");
    });
}

#[gpui_kit::test]
fn the_views_of_the_team_do_not_lie_on_its_headline(cx: &mut TestAppContext) {
    in_every_window(Scene::Team, cx, |told, edge, cx| {
        let figures = there(cx, ids::TEAM_FIGURES, told);
        let view = there(cx, ids::TEAM_VIEW, told);
        let replay = there(cx, ids::TEAM_REPLAY, told);
        assert!(replay.right() <= edge, "{told}: replay {replay:?}");
        assert!(!view.intersects(&replay), "{told}: {view:?} {replay:?}");
        let is_below = view.top() >= figures.bottom();
        let words = there(cx, ids::TEAM_COUNT, told);
        assert!(
            is_below || words.right() <= view.left() + px(10.),
            "{told}: {words:?} {view:?}"
        );
    });
}

#[gpui_kit::test]
fn the_board_does_not_lie_on_the_names_of_the_devices(cx: &mut TestAppContext) {
    in_every_window(Scene::Preview, cx, |told, edge, cx| {
        let surfaces = there(cx, ids::PREVIEW_SURFACES, told);
        let board = there(cx, ids::PREVIEW_BOARD, told);
        assert!(board.right() <= edge, "{told}: board {board:?}");
        assert!(
            board.left() >= surfaces.right() - px(10.),
            "{told}: {surfaces:?} {board:?}"
        );
    });
}
