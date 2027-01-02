use ade_core::{EventBus, Scene, TextSize, time};
use ade_ui::cockpit::PanelTab;
use ade_ui::{ids, stage, text_size};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::agent::settle;
use crate::support::pointer::bounds;
use crate::support::{cockpit, frame, open_on};

const AIR_OF_A_TAB: Pixels = px(10.);
const BETWEEN_TABS: Pixels = px(4.);
const MOST_TABS: usize = 7;
const FILES_BESIDE_THE_EDITOR: usize = 6;
const WINDOWS: [(f32, f32); 3] = [(880., 640.), (1_000., 700.), (1_440., 900.)];

fn in_every_window(
    (scene, tab, is_in_the_editor): (Scene, PanelTab, bool),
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
    cockpit(&shell, cx).update(cx, |cockpit, cx| {
        if is_in_the_editor {
            cockpit.show_code(cx);
        }
        cockpit.show_panel(tab, cx);
    });
    frame(cx);
    for tongue in Tongue::ALL {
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

fn the_tabs_leave_the_way_apart_its_place(
    chosen: usize,
    told: &str,
    edge: Pixels,
    cx: &mut VisualTestContext,
) {
    let apart = there(cx, ids::PANEL_APART, told);
    assert!(apart.right() <= edge, "{told}: the way apart {apart:?}");
    let shown: Vec<(usize, Bounds<Pixels>)> = cx.update(|window, _| {
        let tabs = window.within(ids::PANEL_TABS);
        (0..MOST_TABS)
            .filter_map(|at| tabs.try_find(at).map(|tab| (at, tab.bounds())))
            .collect()
    });
    assert!(
        shown.iter().any(|(at, _)| *at == chosen),
        "{told}: the chosen tab is put away, {shown:?}"
    );
    for (at, tab) in &shown {
        assert!(
            tab.right() + BETWEEN_TABS <= apart.left(),
            "{told}: tab {at} {tab:?} {apart:?}"
        );
    }
    if let Some(more) = bounds(cx, ids::PANEL_TABS_MORE) {
        let last = shown.iter().map(|(_, tab)| tab.right());
        assert!(
            last.fold(Pixels::ZERO, Pixels::max) <= more.left(),
            "{told}: {more:?}"
        );
        assert!(more.right() <= apart.left(), "{told}: {more:?} {apart:?}");
    }
}

#[gpui_kit::test]
fn the_tab_of_the_team_is_never_put_away_while_it_is_open(cx: &mut TestAppContext) {
    in_every_window(
        (Scene::Team, PanelTab::Team, false),
        cx,
        |told, edge, cx| {
            the_tabs_leave_the_way_apart_its_place(3, told, edge, cx);
        },
    );
}

#[gpui_kit::test]
fn the_tabs_and_the_buttons_of_the_changes_stay_in_the_window(cx: &mut TestAppContext) {
    let changes = (Scene::Road, PanelTab::Changes, false);
    in_every_window(changes, cx, |told, edge, cx| {
        the_tabs_leave_the_way_apart_its_place(0, told, edge, cx);
        let commit = there(cx, ids::CHANGES_COMMIT, told);
        assert!(commit.right() <= edge, "{told}: commit {commit:?}");
        if let Some(more) = bounds(cx, ids::CHANGES_MORE) {
            assert!(!more.intersects(&commit), "{told}: {more:?} {commit:?}");
            assert!(more.right() <= edge, "{told}: more {more:?}");
        }
    });
}

#[gpui_kit::test]
fn the_tabs_beside_the_editor_keep_their_gap_before_the_way_apart(cx: &mut TestAppContext) {
    let files = (Scene::Road, PanelTab::Files, true);
    in_every_window(files, cx, |told, edge, cx| {
        the_tabs_leave_the_way_apart_its_place(FILES_BESIDE_THE_EDITOR, told, edge, cx);
    });
}

#[gpui_kit::test]
fn the_way_to_the_whole_team_does_not_lie_on_its_headline(cx: &mut TestAppContext) {
    in_every_window(
        (Scene::Team, PanelTab::Team, false),
        cx,
        |told, edge, cx| {
            let figures = there(cx, ids::TEAM_FIGURES, told);
            let whole = there(cx, ids::TEAM_WHOLE, told);
            assert!(whole.right() <= edge, "{told}: the way out {whole:?}");
            let words = there(cx, ids::TEAM_COUNT, told);
            assert!(words.right() <= whole.left(), "{told}: {words:?} {whole:?}");
            assert!(figures.right() <= whole.left(), "{told}: {figures:?}");
        },
    );
}

#[gpui_kit::test]
fn the_board_does_not_lie_on_the_names_of_the_devices(cx: &mut TestAppContext) {
    let preview = (Scene::Preview, PanelTab::Preview, false);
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
