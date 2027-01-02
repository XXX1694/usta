use ade_ui::cockpit::Chapter;
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, press};
use crate::support::open;
use crate::support::pointer::bounds;
use crate::support::settings::click;
use crate::support::wakeups::pass;

fn at_the_settings(
    cx: &mut TestAppContext,
    height: f32,
) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(height)));
    press(cx, "cmd-,");
    pass(3, cx);
    (shell, cx)
}

fn chosen(cx: &mut VisualTestContext) -> Vec<Chapter> {
    let all = Chapter::ALL.into_iter();
    all.filter(|chapter| {
        cx.update(|window, _| {
            let way = window.try_find(chapter.way());
            way.and_then(|way| way.selected()) == Some(true)
        })
    })
    .collect()
}

#[gpui_kit::test]
fn a_setting_is_found_by_every_word_its_row_shows(cx: &mut TestAppContext) {
    let (_, cx) = at_the_settings(cx, 900.);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    pass(3, cx);
    press(cx, "cmd-f");
    pass(2, cx);
    for button in [
        ids::SETTINGS_MODEL,
        ids::SETTINGS_EFFORT,
        ids::SETTINGS_MODE,
        ids::SETTINGS_THEME,
        ids::SETTINGS_ACCENT,
        ids::SETTINGS_GLASS,
        ids::SETTINGS_DENSITY,
        ids::SETTINGS_FONT,
        ids::SETTINGS_TONGUE,
        ids::SETTINGS_COMMUNITY_THEMES,
        ids::SETTINGS_SAVE_THEME,
        ids::SETTINGS_FORM_ON_SAVE,
        ids::SETTINGS_MAC_NOTES,
        ids::SETTINGS_LISTEN,
        ids::SETTINGS_LID_MORE,
        ids::SETTINGS_MOTION_SYSTEM,
        ids::SETTINGS_HOW_MANY,
        ids::SETTINGS_VERSION,
    ] {
        let label = cx.update(|window, _| {
            let button = window.try_find(button);
            button.and_then(|button| button.label().map(str::to_owned))
        });
        let label = label.unwrap_or_else(|| panic!("{button} is on the page and has a name"));
        cx.update(|window, cx| window.input(&label, cx));
        pass(3, cx);
        assert!(
            bounds(cx, button).is_some(),
            "{button} by \u{201c}{label}\u{201d}"
        );
        press(cx, "escape");
        pass(3, cx);
    }
}

#[gpui_kit::test]
fn the_mark_stays_on_the_shortcuts_while_a_key_is_asked_about(cx: &mut TestAppContext) {
    for height in [900., 684.] {
        let (_, cx) = at_the_settings(cx, height);
        click(Chapter::Shortcuts.way(), cx);
        pass(4, cx);
        assert_eq!(chosen(cx), [Chapter::Shortcuts]);
        press(cx, "cmd-f");
        cx.update(|window, cx| window.click(ids::KEYS_SEARCH, cx));
        cx.update(|window, cx| window.input("side", cx));
        pass(4, cx);
        click(Chapter::Shortcuts.way(), cx);
        pass(4, cx);
        click(ids::keys_of("OpenBeside"), cx);
        pass(2, cx);
        assert_eq!(chosen(cx), [Chapter::Shortcuts], "at {height}");
        press(cx, "cmd-j");
        pass(4, cx);
        assert!(bounds(cx, ids::KEYS_MOVE).is_some(), "the key is taken");
        assert_eq!(chosen(cx), [Chapter::Shortcuts], "at {height}");
    }
}
