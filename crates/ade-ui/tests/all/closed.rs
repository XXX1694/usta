use ade_ui::closed::{Part, as_in_a_release, hides};
use ade_ui::{ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{MenuItem, TestAppContext, VisualTestContext};

use crate::support::{feed, frame, open, open_session, world};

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

fn walks_past(place: &'static str, keys: &str, cx: &mut VisualTestContext) {
    if !keys.is_empty() {
        cx.update(|window, cx| window.press(keys, cx));
    }
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(place).is_some(), "{place} is on the screen");
        for part in Part::ALL {
            for mark in part.marks() {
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
