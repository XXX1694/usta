use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, OwnKeys};
use ade_ui::prefs;
use ade_ui::shortcuts::{
    self, Layout, NewTerminal, NextSession, PreviousSession, Refusal, StopAgent, ToggleSidebar,
};
use gpui_kit::{
    Action, KeybindingKeystroke, Keystroke, TestAppContext, VisualTestContext, px, size,
};

use crate::support::keys::{bind, press};
use crate::support::{feed, open, project, session, world};

pub fn chosen(entries: &[(&str, &[&str])]) -> OwnKeys {
    let mut own = OwnKeys::default();
    for (command, keys) in entries {
        own.choose(command, keys.iter().map(|key| (*key).to_owned()).collect());
    }
    own
}

fn key(written: &'static str) -> Keystroke {
    Keystroke::parse(written).unwrap()
}

pub fn first(layout: &Layout, command: &str) -> Option<String> {
    layout.first_key(command).map(|key| layout.spelled(key))
}

pub fn bound(action: &dyn Action, cx: &mut VisualTestContext) -> Vec<String> {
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

#[gpui_kit::test]
fn a_chosen_key_runs_its_command_and_the_old_one_does_nothing(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    let cockpit = bind(&shell, cx);
    let shown = |cx: &mut VisualTestContext| cockpit.read_with(cx, |it, _| it.projects_open());
    assert!(!shown(cx));

    cx.update(|_, cx| {
        prefs::change(cx, |prefs| {
            prefs.keys = chosen(&[("ToggleSidebar", &["cmd-shift-y"])])
        });
    });
    press(cx, "cmd-b");
    assert!(!shown(cx), "the old key is free");
    press(cx, "cmd-shift-y");
    assert!(shown(cx), "the projects come on the chosen key");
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
        for taken in ["cmd-shift-q", "cmd-alt-d"] {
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
            "alt-up",
            "ctrl-6",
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
            "cmd-alt-g",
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
