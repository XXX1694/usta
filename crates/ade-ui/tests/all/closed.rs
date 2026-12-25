use ade_core::Scene;
use ade_ui::closed::{Part, as_in_a_release, as_in_a_release_without, hides};
use ade_ui::cockpit::CenterView;
use ade_ui::project::ProjectTab;
use ade_ui::shortcuts::{OpenSettings, SaveDecision};
use ade_ui::{gallery, ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Action as _, MenuItem, TestAppContext, VisualTestContext};

use crate::support::settings::desk;
use crate::support::{cockpit, feed, frame, open, open_session, world};

#[test]
fn no_command_menu_or_key_of_a_release_leads_to_what_is_not_ready() {
    as_in_a_release(|| {
        for command in shortcuts::commands() {
            assert!(!hides(&*(command.action)()), "{}", command.label);
        }
        for menu in shortcuts::menus() {
            for item in &menu.items {
                if let MenuItem::Action { name, action, .. } = item {
                    assert!(!hides(&**action), "{name}");
                }
            }
        }
    });
}

#[gpui_kit::test]
fn a_release_has_knowledge_with_its_command_and_its_tab(cx: &mut TestAppContext) {
    as_in_a_release(|| {
        let commands = shortcuts::commands();
        let mut names = commands.iter().map(|command| (command.action)().name());
        assert!(names.any(|name| name == SaveDecision.name()));
        let (shell, cx) = open(cx, None);
        let desk = desk(&shell, |_| {}, cx);
        desk.show(ProjectTab::Kit, cx);
        cx.update(|window, _| assert!(window.try_find(ids::KNOWLEDGE_LIST).is_some()));
    });
}

fn walks_past(place: &'static str, keys: &str, cx: &mut VisualTestContext) {
    if !keys.is_empty() {
        cx.update(|window, cx| window.press(keys, cx));
    }
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(place).is_some(), "{place} is on the screen");
        for part in Part::ALL.into_iter().filter(|part| !part.is_open()) {
            for mark in part.behind().marks {
                assert!(window.try_find(*mark).is_none(), "{mark} in {place}");
            }
        }
    });
}

#[gpui_kit::test]
fn nothing_in_the_window_of_a_release_shows_what_is_not_ready(cx: &mut TestAppContext) {
    as_in_a_release(|| {
        let (shell, cx) = open(cx, None);
        let (_, running, _, events) = world();
        feed(&shell, cx, events);
        cx.update(|window, cx| {
            shortcuts::bind_keys(cx);
            shortcuts::bind(&shell, window, cx);
        });
        walks_past(ids::HOME_SCROLL, "cmd-shift-h", cx);
        open_session(&shell, cx, running.id);
        walks_past(ids::COMPOSER, "", cx);
        walks_past(ids::SETTINGS, "cmd-,", cx);
        walks_past(ids::PALETTE, "cmd-k", cx);
    });
}

#[gpui_kit::test]
fn every_name_behind_a_door_is_the_name_of_something(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, None);
    let actions: Vec<&str> = cx.update(|_, cx| cx.all_action_names().to_vec());
    let (samples, scenes) = (gallery::titles(), Scene::ALL.map(|scene| scene.name()));
    for part in Part::ALL {
        let behind = part.behind();
        for (names, known) in [
            (behind.actions, actions.as_slice()),
            (behind.samples, samples.as_slice()),
            (behind.scenes, scenes.as_slice()),
        ] {
            for name in names {
                assert!(known.contains(name), "{part:?}: nothing is called {name}");
            }
        }
    }
}

#[test]
fn a_command_and_its_action_stand_behind_the_same_door() {
    for command in shortcuts::every_command() {
        let action = (command.action)();
        for part in Part::ALL {
            let is_named = part.behind().actions.contains(&action.name());
            assert_eq!(command.part == Some(part), is_named, "{}", command.label);
        }
    }
}

#[gpui_kit::test]
fn a_shut_action_is_nowhere_and_does_nothing_when_it_comes(cx: &mut TestAppContext) {
    as_in_a_release_without(&["usta::OpenSettings"], || {
        assert_eq!(OpenSettings.name(), "usta::OpenSettings");
        let leads_there = |action: &dyn gpui_kit::Action| action.name() == OpenSettings.name();
        assert!(
            !shortcuts::commands()
                .iter()
                .any(|it| leads_there(&*(it.action)()))
        );
        let menus = shortcuts::menus();
        let mut items = menus.iter().flat_map(|menu| &menu.items);
        assert!(
            !items.any(
                |item| matches!(item, MenuItem::Action { action, .. } if leads_there(&**action))
            )
        );

        let (shell, cx) = open(cx, None);
        let cockpit = cockpit(&shell, cx);
        cx.update(|window, cx| {
            shortcuts::bind_keys(cx);
            shortcuts::bind(&shell, window, cx);
            window.press("cmd-,", cx);
        });
        frame(cx);
        cx.dispatch_action(OpenSettings);
        frame(cx);
        let view = cockpit.read_with(cx, |cockpit, _| cockpit.view());
        assert_ne!(view, CenterView::Settings);
    });
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cx.update(|window, cx| shortcuts::bind(&shell, window, cx));
    cx.dispatch_action(OpenSettings);
    frame(cx);
    let view = cockpit.read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(view, CenterView::Settings, "and it does when it is open");
}
