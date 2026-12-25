use ade_core::{EventBus, Scene, TextSize, time};
use ade_ui::cockpit::PanelTab;
use ade_ui::{ids, stage, text_size};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::agent::settle;
use crate::support::pointer::bounds;
use crate::support::{cockpit, frame, open_on};

const TONGUES: [Tongue; 2] = [Tongue::English, Tongue::Russian];
const AIR_OF_A_TAB: Pixels = px(10.);
const WINDOWS: [(f32, f32); 3] = [(880., 640.), (1_000., 700.), (1_440., 900.)];

fn in_every_window(
    (scene, tab): (Scene, PanelTab),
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
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.show_panel(tab, cx));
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

fn tab_of(cx: &mut VisualTestContext, id: &'static str, at: usize) -> Bounds<Pixels> {
    cx.update(|window, _| window.within(id).find(at).bounds())
}

#[gpui_kit::test]
fn the_tabs_and_the_buttons_of_the_changes_stay_in_the_window(cx: &mut TestAppContext) {
    let changes = (Scene::Chat, PanelTab::Changes);
    in_every_window(changes, cx, |told, edge, cx| {
        let last = tab_of(cx, ids::PANEL_TABS, 3);
        assert!(last.right() <= edge, "{told}: the last tab {last:?}");
        let commit = there(cx, ids::CHANGES_COMMIT, told);
        assert!(commit.right() <= edge, "{told}: commit {commit:?}");
        if let Some(more) = bounds(cx, ids::CHANGES_MORE) {
            assert!(!more.intersects(&commit), "{told}: {more:?} {commit:?}");
            assert!(more.right() <= edge, "{told}: more {more:?}");
        }
    });
}

#[gpui_kit::test]
fn the_views_of_the_team_do_not_lie_on_its_headline(cx: &mut TestAppContext) {
    in_every_window((Scene::Team, PanelTab::Team), cx, |told, edge, cx| {
        let figures = there(cx, ids::TEAM_FIGURES, told);
        let [tree, time] = [0, 1].map(|at| tab_of(cx, ids::TEAM_VIEW, at));
        let replay = there(cx, ids::TEAM_REPLAY, told);
        assert!(replay.right() <= edge, "{told}: replay {replay:?}");
        assert!(!time.intersects(&replay), "{told}: {time:?} {replay:?}");
        let is_below = tree.top() >= figures.bottom();
        let words = there(cx, ids::TEAM_COUNT, told);
        assert!(
            is_below || words.right() <= tree.left() + AIR_OF_A_TAB,
            "{told}: {words:?} {tree:?}"
        );
    });
}

#[gpui_kit::test]
fn the_board_does_not_lie_on_the_names_of_the_devices(cx: &mut TestAppContext) {
    let preview = (Scene::Preview, PanelTab::Preview);
    in_every_window(preview, cx, |told, edge, cx| {
        let last = tab_of(cx, ids::PREVIEW_SURFACES, 1);
        let board = there(cx, ids::PREVIEW_BOARD, told);
        assert!(board.right() <= edge, "{told}: board {board:?}");
        assert!(
            board.left() >= last.right() - AIR_OF_A_TAB,
            "{told}: {last:?} {board:?}"
        );
    });
}
