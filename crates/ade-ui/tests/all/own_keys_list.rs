use ade_core::{OwnKeys, Prefs};
use ade_ui::cockpit::CenterView;
use ade_ui::prefs::{self, Loaded, SAVE_DELAY};
use ade_ui::shortcuts::{self, Layout, OpenPalette, TogglePanel};
use ade_ui::{Shell, ids, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::own_keys::{bound, chosen, first};
use crate::support::keys::{bind, has_focus, press};
use crate::support::{cockpit, frame, open};

fn at_the_keys(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(9000.)));
    press(cx, "cmd-,");
    (shell, cx)
}

fn click(cx: &mut VisualTestContext, id: impl Into<ElementId>) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

fn is_shown(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn own(cx: &mut VisualTestContext) -> OwnKeys {
    cx.update(|_, cx| prefs::read(cx).keys.clone())
}

#[gpui_kit::test]
fn new_keys_are_recorded_in_the_list_and_survive_a_restart(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    let (_, cx) = at_the_keys(cx);
    let loaded = Loaded::read(Some(file.clone()));
    cx.update(|_, cx| prefs::install(loaded, cx));

    click(cx, ids::keys_of("ShowTeam"));
    assert!(has_focus(cx, ids::keys_of("ShowTeam")));
    press(cx, "k");
    assert!(is_shown(cx, ids::KEYS_TOLD), "a bare letter is refused");
    press(cx, "cmd-shift-y");
    assert!(!is_shown(cx, ids::KEYS_TOLD));
    assert_eq!(own(cx), chosen(&[("ShowTeam", &["cmd-shift-y"])]));
    assert!(is_shown(cx, ids::usual_keys_of("ShowTeam")));

    cx.executor().advance_clock(SAVE_DELAY);
    cx.run_until_parked();
    assert_eq!(Prefs::load(&file).unwrap().keys, own(cx));
    let again = Loaded::read(Some(file));
    cx.update(|_, cx| {
        prefs::install(again, cx);
        shortcuts::bind_keys(cx);
        let layout = Layout::in_force(cx);
        assert_eq!(first(&layout, "ShowTeam").as_deref(), Some("cmd-shift-y"));
    });

    click(cx, ids::usual_keys_of("ShowTeam"));
    assert!(own(cx).is_empty());
}

#[gpui_kit::test]
fn a_taken_key_is_moved_only_after_a_yes(cx: &mut TestAppContext) {
    let (shell, cx) = at_the_keys(cx);
    let cockpit = cockpit(&shell, cx);
    let panel = |cx: &mut VisualTestContext| cockpit.read_with(cx, |it, _| it.panel_shown());
    let before = panel(cx);

    click(cx, ids::keys_of("ToggleSidebar"));
    press(cx, "cmd-j");
    assert_eq!(panel(cx), before, "the key is recorded, not run");
    assert!(is_shown(cx, ids::KEYS_MOVE));
    assert!(own(cx).is_empty());
    press(cx, "escape");
    assert!(!is_shown(cx, ids::KEYS_MOVE));
    let view = cockpit.read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(view, CenterView::Settings, "Escape only ends the recording");

    press(cx, "enter");
    press(cx, "cmd-j");
    press(cx, "enter");
    assert_eq!(own(cx), chosen(&[("ToggleSidebar", &["cmd-j"])]));
    assert!(bound(&TogglePanel, cx).is_empty());
    assert!(is_shown(cx, ids::KEYS_RESTORE));

    click(cx, ids::KEYS_RESTORE);
    assert!(own(cx).is_empty());
    let told = cx.update(|_, cx| toasts::shown(cx));
    assert_eq!(told.len(), 1, "and it can be undone");
}

#[gpui_kit::test]
fn the_keyboard_alone_changes_and_removes_keys(cx: &mut TestAppContext) {
    let (_, cx) = at_the_keys(cx);
    click(cx, ids::keys_of("OpenPalette"));
    press(cx, "escape");
    press(cx, "down");
    assert!(has_focus(cx, ids::keys_of("NewSession")));
    press(cx, "enter");
    press(cx, "backspace");
    assert_eq!(own(cx), chosen(&[("NewSession", &[])]));
    press(cx, "up");
    assert!(has_focus(cx, ids::keys_of("OpenPalette")));
    assert!(!bound(&OpenPalette, cx).is_empty());
}

#[gpui_kit::test]
fn the_list_is_searched_by_name_and_by_keys(cx: &mut TestAppContext) {
    let (_, cx) = at_the_keys(cx);
    for (typed, found, gone) in [
        ("projects", "ToggleSidebar", "TogglePanel"),
        ("cmd j", "TogglePanel", "ToggleSidebar"),
    ] {
        click(cx, ids::KEYS_SEARCH);
        press(cx, "cmd-a");
        cx.update(|window, cx| window.input(typed, cx));
        frame(cx);
        assert!(is_shown(cx, ids::keys_row(found)), "{typed}");
        assert!(!is_shown(cx, ids::keys_row(gone)), "{typed}");
    }
}
