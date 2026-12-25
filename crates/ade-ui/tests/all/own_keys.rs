use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, OwnKeys, Prefs};
use ade_ui::cockpit::CenterView;
use ade_ui::prefs::{self, Loaded, SAVE_DELAY};
use ade_ui::shortcuts::{
    self, Layout, NewTerminal, NextSession, OpenPalette, PreviousSession, Refusal, StopAgent,
    TogglePanel, ToggleSidebar,
};
use ade_ui::{Shell, ids, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Action, ElementId, Entity, KeybindingKeystroke, Keystroke, TestAppContext, VisualTestContext,
    px, size,
};

use crate::support::keys::{bind, has_focus, press};
use crate::support::{cockpit, feed, frame, open, project, session};

fn chosen(entries: &[(&str, &[&str])]) -> OwnKeys {
    let mut own = OwnKeys::default();
    for (command, keys) in entries {
        own.choose(command, keys.iter().map(|key| (*key).to_owned()).collect());
    }
    own
}

fn key(written: &'static str) -> Keystroke {
    Keystroke::parse(written).unwrap()
}

fn first(layout: &Layout, command: &str) -> Option<String> {
    layout.first_key(command).map(|key| layout.spelled(key))
}

fn bound(action: &dyn Action, cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        let os = cx.platform_info().os;
        let keymap = cx.key_bindings();
        let keymap = keymap.borrow();
        let bindings = keymap.bindings_for_action(action);
        bindings
            .map(|binding| binding.keystrokes()[0].unparse(os))
            .collect()
    })
}

fn at_the_keys(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(4000.)));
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
fn a_chosen_key_runs_its_command_and_the_old_one_does_nothing(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = bind(&shell, cx);
    let shown = |cx: &mut VisualTestContext| cockpit.read_with(cx, |it, _| it.sidebar_shown());
    assert!(shown(cx));

    cx.update(|_, cx| {
        prefs::change(cx, |prefs| {
            prefs.keys = chosen(&[("ToggleSidebar", &["cmd-shift-y"])])
        });
    });
    press(cx, "cmd-b");
    assert!(shown(cx), "the old key is free");
    press(cx, "cmd-shift-y");
    assert!(!shown(cx));
    let keys = bound(&ToggleSidebar, cx);
    assert_eq!(
        keys.first(),
        Some(&"cmd-shift-y".to_owned()),
        "the menu reads the first"
    );
    assert_eq!(keys.last(), keys.first(), "a tooltip reads the last");
    cx.update(|_, cx| {
        let layout = Layout::in_force(cx);
        let written = layout.first_key("ToggleSidebar").map(shortcuts::shown);
        #[cfg(target_os = "macos")]
        assert_eq!(written.as_deref(), Some("⇧⌘Y"));
        assert!(written.is_some());
    });
}

#[gpui_kit::test]
fn the_keys_of_the_kit_outlive_a_change(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let foreign = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            let names = keymap.bindings().map(|binding| binding.action().name());
            names.filter(|name| !name.starts_with("usta::")).count()
        })
    };
    let before = foreign(cx);
    assert!(before > 0);
    for key in ["cmd-shift-y", "cmd-shift-u"] {
        cx.update(|_, cx| {
            prefs::change(cx, |prefs| {
                prefs.keys = chosen(&[("ToggleSidebar", &[key])])
            });
        });
    }
    assert_eq!(foreign(cx), before);
}

#[gpui_kit::test]
fn a_sign_with_shift_works_the_way_macos_spells_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let one = session(&harbor, "Export to CSV", AgentStatus::Working);
    let two = session(&harbor, "Tidy the theme", AgentStatus::Idle);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(one)),
            BusEvent::Session(Arc::new(two)),
        ],
    );
    let cockpit = bind(&shell, cx);
    let listed = cockpit.read_with(cx, |cockpit, _| cockpit.listed_sessions());
    for (next, previous) in [("cmd-shift-]", "cmd-shift-["), ("cmd-}", "cmd-{")] {
        press(cx, "cmd-1");
        press(cx, next);
        let shown = cockpit.read_with(cx, |cockpit, _| cockpit.shown_session());
        assert_eq!(shown, Some(listed[1]), "{next}");
        press(cx, previous);
        let shown = cockpit.read_with(cx, |cockpit, _| cockpit.shown_session());
        assert_eq!(shown, Some(listed[0]), "{previous}");
    }
}

#[gpui_kit::test]
fn every_key_with_shift_and_a_sign_is_bound_in_both_spellings(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let twins: [(&dyn Action, &str, &str); 4] = [
        (&NextSession, "cmd-shift-]", "cmd-}"),
        (&PreviousSession, "cmd-shift-[", "cmd-{"),
        (&NewTerminal, "ctrl-shift-`", "ctrl-~"),
        (&StopAgent, "cmd-shift-.", "cmd->"),
    ];
    for (action, with_shift, without) in twins {
        let keys = bound(action, cx);
        for spelled in [with_shift, without] {
            assert!(
                keys.iter().any(|key| key == spelled),
                "{spelled} in {keys:?}"
            );
        }
    }
    let missing = cx.update(|_, cx| {
        let keymap = cx.key_bindings();
        let keymap = keymap.borrow();
        let own = keymap
            .bindings()
            .filter(|binding| binding.action().name().starts_with("usta::"));
        let own: Vec<_> = own
            .filter_map(|binding| Some((binding.action().name(), binding.keystrokes().first()?)))
            .collect();
        let with_a_sign = own.iter().filter(|(_, key)| {
            let sign = key.key().chars().next().unwrap_or('a');
            key.modifiers().shift && key.key().len() == 1 && !sign.is_ascii_alphabetic()
        });
        let missing = with_a_sign.filter(|(name, key)| {
            let twin = |other: &&(&str, &KeybindingKeystroke)| {
                let mut plain = *key.modifiers();
                plain.shift = false;
                other.0 == *name && *other.1.modifiers() == plain && other.1.key().len() == 1
            };
            !own.iter().any(|other| twin(&other))
        });
        missing.map(|(name, _)| *name).collect::<Vec<_>>()
    });
    assert!(
        missing.is_empty(),
        "{missing:?} would be dead on a real keyboard"
    );
}

#[gpui_kit::test]
fn a_key_moves_from_one_command_to_another_and_comes_back(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, None);
    cx.update(|_, cx| {
        let usual = Layout::of(&OwnKeys::default(), cx);
        assert_eq!(
            usual.owner(&key("cmd-j"), "ToggleSidebar"),
            Some("TogglePanel")
        );
        assert_eq!(usual.changed(), 0);

        let own = usual.given(&OwnKeys::default(), "ToggleSidebar", &key("cmd-j"));
        let moved = Layout::of(&own, cx);
        assert_eq!(first(&moved, "ToggleSidebar").as_deref(), Some("cmd-j"));
        assert_eq!(first(&moved, "TogglePanel"), None);
        assert!(moved.is_changed("TogglePanel") && moved.is_changed("ToggleSidebar"));
        assert_eq!(moved.changed(), 2);
        assert_eq!(own.written().count(), 1, "only the difference is kept");

        let own = moved.restored(&own, "TogglePanel");
        let back = Layout::of(&own, cx);
        assert_eq!(first(&back, "TogglePanel").as_deref(), Some("cmd-j"));
        assert_eq!(first(&back, "ToggleSidebar").as_deref(), Some("cmd-b"));
        assert!(own.is_empty());
    });
}

#[gpui_kit::test]
fn other_keys_of_a_command_stay_until_it_has_none(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, None);
    cx.update(|_, cx| {
        let usual = Layout::of(&OwnKeys::default(), cx);
        let own = usual.given(&OwnKeys::default(), "OpenPalette", &key("cmd-shift-y"));
        let changed = Layout::of(&own, cx);
        assert_eq!(
            first(&changed, "OpenPalette").as_deref(),
            Some("cmd-shift-y")
        );
        assert_eq!(changed.owner(&key("cmd-p"), ""), Some("OpenPalette"));
        assert_eq!(changed.owner(&key("cmd-k"), ""), None);
        let own = changed.emptied(&own, "OpenPalette");
        let empty = Layout::of(&own, cx);
        assert_eq!(first(&empty, "OpenPalette"), None);
        assert_eq!(empty.owner(&key("cmd-p"), ""), None);
        assert_eq!(empty.unread(), 0);
    });
}

#[gpui_kit::test]
fn what_macos_the_terminal_and_the_fields_need_is_refused(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, None);
    cx.update(|_, cx| {
        let layout = Layout::of(&OwnKeys::default(), cx);
        let refused = |written: &'static str| layout.refusal(&key(written));
        for taken in [
            "cmd-q", "cmd-h", "cmd-m", "cmd-c", "cmd-v", "cmd-x", "cmd-z", "cmd-a",
        ] {
            assert_eq!(refused(taken), Some(Refusal::OfMacOs), "{taken}");
        }
        assert_eq!(refused("cmd-shift-4"), Some(Refusal::OfMacOs));
        assert_eq!(
            refused("cmd-$"),
            Some(Refusal::OfMacOs),
            "as the keyboard says it"
        );
        for taken in [
            "ctrl-r",
            "ctrl-shift-r",
            "ctrl-alt-c",
            "ctrl-[",
            "ctrl-space",
            "alt-b",
        ] {
            assert_eq!(refused(taken), Some(Refusal::OfTerminal), "{taken}");
        }
        assert_eq!(refused("f5"), Some(Refusal::Bare));
        assert_eq!(refused("shift-k"), Some(Refusal::Bare));
        assert_eq!(refused("cmd-enter"), Some(Refusal::OfUsta));
        assert_eq!(refused("cmd-4"), Some(Refusal::OfUsta));
        #[cfg(target_os = "macos")]
        assert_eq!(refused("cmd-left"), Some(Refusal::OfFields));
        for free in [
            "cmd-shift-y",
            "ctrl-tab",
            "ctrl-`",
            "ctrl-cmd-r",
            "cmd-alt-d",
            "cmd-j",
        ] {
            assert_eq!(refused(free), None, "{free}");
        }
    });
}

#[gpui_kit::test]
fn what_cannot_be_read_is_counted_and_leaves_the_usual_keys(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, None);
    let own = chosen(&[
        ("NoSuchCommand", &["cmd-shift-y"]),
        ("NewSession", &["cmd-nowhere"]),
        ("ToggleSidebar", &["ctrl-r"]),
        ("GoHome", &["cmd-shift-y"]),
        ("TogglePanel", &["cmd-shift-y"]),
        ("Quit", &["cmd-shift-y"]),
    ]);
    cx.update(|_, cx| {
        let layout = Layout::of(&own, cx);
        assert_eq!(first(&layout, "NewSession").as_deref(), Some("cmd-n"));
        assert_eq!(first(&layout, "ToggleSidebar").as_deref(), Some("cmd-b"));
        assert_eq!(first(&layout, "GoHome").as_deref(), Some("cmd-shift-y"));
        assert_eq!(first(&layout, "TogglePanel").as_deref(), Some("cmd-j"));
        assert_eq!(layout.unread(), 5);
    });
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
        ("sidebar", "ToggleSidebar", "TogglePanel"),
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
