use ade_ui::cockpit::{CenterView, Chapter};
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::snapshots;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, Role, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::settings::click;
use crate::support::wakeups::pass;
use crate::support::{cockpit, frame, open};

const AROUND_A_WORD: f32 = 9.4;
const AROUND_AN_ICON: f32 = 6.;
const LEAST: (f32, f32) = (880., 678.);

fn at_the_settings(
    cx: &mut TestAppContext,
    (width, height): (f32, f32),
) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.simulate_resize(size(px(width), px(height)));
    press(cx, "cmd-,");
    pass(3, cx);
    (shell, cx)
}

fn is_shown(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn shown(cx: &mut VisualTestContext) -> Vec<Chapter> {
    let all = Chapter::ALL.into_iter();
    all.filter(|chapter| is_shown(cx, chapter.island()))
        .collect()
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

fn types(cx: &mut VisualTestContext, text: &str) {
    cx.update(|window, cx| window.input(text, cx));
    pass(3, cx);
}

fn view(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> CenterView {
    cockpit(shell, cx).read_with(cx, |cockpit, _| cockpit.view())
}

pub fn words_at_the_right_end_on_one_line(cx: &mut VisualTestContext) -> usize {
    let line = bounds(cx, ids::SETTINGS_COUNTS_OPENED).unwrap().right();
    let ends: Vec<(String, f32)> = cx.update(|window, _| {
        let words = snapshots(window).into_iter();
        let with_a_plate = [
            ElementId::from(Chapter::Shortcuts.island()),
            ids::CONNECTIONS_HEAD.into(),
        ];
        let words = words.filter(|word| !word.path().iter().any(|id| with_a_plate.contains(id)));
        let words = words.filter(|word| word.role() == Some(Role::Button));
        let ends = words.map(|word| {
            let name = word.label().unwrap_or_default().to_owned();
            (name, f32::from(word.bounds().right() - line))
        });
        ends.filter(|(_, over)| over.abs() < AROUND_A_WORD * 2.)
            .collect()
    });
    let is_around = |over: f32, pad: f32| (over - pad).abs() < 1.;
    let stands = |over: f32| is_around(over, AROUND_A_WORD) || is_around(over, AROUND_AN_ICON);
    let astray: Vec<_> = ends.iter().filter(|(_, over)| !stands(*over)).collect();
    assert!(astray.is_empty(), "{astray:?}");
    ends.len()
}

#[gpui_kit::test]
fn every_word_to_press_at_the_right_ends_on_the_line_of_the_switches(cx: &mut TestAppContext) {
    let (_, cx) = at_the_settings(cx, (1440., 900.));
    let words = words_at_the_right_end_on_one_line(cx);
    assert!(words > 5, "{words}");
}

#[gpui_kit::test]
fn every_chapter_is_an_island_of_its_own_with_a_way_to_it(cx: &mut TestAppContext) {
    let (_, cx) = at_the_settings(cx, (1440., 900.));
    let page = bounds(cx, ids::SETTINGS_SCROLL).unwrap();
    let chapters = shown(cx);
    assert!(chapters.len() >= 10, "{chapters:?}");
    assert_eq!(chosen(cx), [chapters[0]]);
    for pair in chapters.windows(2) {
        let above = bounds(cx, pair[0].island()).unwrap();
        let below = bounds(cx, pair[1].island()).unwrap();
        assert_eq!(below.top() - above.bottom(), px(8.), "{pair:?}");
    }
    for chapter in chapters {
        click(chapter.way(), cx);
        pass(4, cx);
        let island = bounds(cx, chapter.island()).unwrap();
        let starts = island.top() - page.top();
        let is_the_end = island.bottom() <= page.bottom() + px(1.);
        assert!(starts.abs() <= px(1.) || is_the_end, "{chapter:?} {starts}");
        assert!(island.top() >= page.top() - px(1.), "{chapter:?}");
        assert_eq!(chosen(cx), [chapter]);
    }
}

#[gpui_kit::test]
fn the_keyboard_alone_finds_a_setting_and_goes_into_its_chapter(cx: &mut TestAppContext) {
    let (shell, cx) = at_the_settings(cx, (1440., 900.));
    let whole = shown(cx);
    press(cx, "cmd-f");
    pass(2, cx);
    types(cx, "notifications");
    assert_eq!(shown(cx), [Chapter::System]);
    assert!(is_shown(cx, ids::SETTINGS_SYSTEM_NOTES));
    assert!(
        !is_shown(cx, ids::SETTINGS_SOUNDS),
        "only what was asked for"
    );

    press(cx, "escape");
    pass(3, cx);
    assert_eq!(shown(cx), whole, "the first Escape empties the search");
    types(cx, "vim");
    press(cx, "enter");
    pass(3, cx);
    press(cx, "tab");
    pass(2, cx);
    let is_inside = cx.update(|window, cx| {
        let held = window.focused(cx);
        held.is_some()
    });
    assert!(is_inside);
    press(cx, "space");
    pass(2, cx);
    assert!(cx.update(|_, cx| ade_ui::prefs::read(cx).vim_keys));

    press(cx, "escape");
    pass(2, cx);
    assert_ne!(view(&shell, cx), CenterView::Settings);
    press(cx, "cmd-,");
    pass(3, cx);
    assert_eq!(shown(cx), whole, "the page opens whole again");
}

#[gpui_kit::test]
fn arrows_walk_the_chapters_and_enter_opens_one(cx: &mut TestAppContext) {
    let (_, cx) = at_the_settings(cx, (1440., 900.));
    let chapters = shown(cx);
    press(cx, "cmd-f");
    pass(2, cx);
    press(cx, "down");
    assert!(has_focus(cx, chapters[0].way()));
    for _ in 0..3 {
        press(cx, "down");
    }
    assert!(has_focus(cx, chapters[3].way()));
    press(cx, "enter");
    pass(4, cx);
    assert_eq!(chosen(cx), [chapters[3]]);
    let page = bounds(cx, ids::SETTINGS_SCROLL).unwrap();
    let island = bounds(cx, chapters[3].island()).unwrap();
    assert!((island.top() - page.top()).abs() <= px(1.));
}

#[gpui_kit::test]
fn a_shortcut_is_found_from_the_search_of_the_page(cx: &mut TestAppContext) {
    let (_, cx) = at_the_settings(cx, (1440., 900.));
    press(cx, "cmd-f");
    pass(2, cx);
    types(cx, "new session");
    assert_eq!(
        shown(cx),
        [Chapter::NewSessions, Chapter::Shortcuts],
        "a chapter by its name, a shortcut by its own"
    );
    assert!(is_shown(cx, ids::keys_row("NewSession")));
    assert!(!is_shown(cx, ids::keys_row("ToggleTerminal")));
    types(cx, " qqq");
    assert_eq!(shown(cx), []);
    assert!(is_shown(cx, ids::SETTINGS_NOTHING));
}

#[gpui_kit::test]
fn the_rows_are_read_whole_in_the_least_window(cx: &mut TestAppContext) {
    let (_, cx) = at_the_settings(cx, LEAST);
    let index = bounds(cx, ids::SETTINGS_INDEX).unwrap();
    let page = bounds(cx, ids::SETTINGS_SCROLL).unwrap();
    assert!(index.right() <= page.left() && index.bottom() <= page.bottom());
    assert!(page.right() <= px(LEAST.0));
    for control in [
        ids::SETTINGS_MODEL,
        ids::SETTINGS_ORCHESTRATOR,
        ids::SETTINGS_ASKS_BEFORE_FINAL,
        ids::SETTINGS_COMMUNITY_THEMES,
        ids::SETTINGS_SAVE_THEME,
        ids::SETTINGS_ADD_THEME,
        ids::SETTINGS_FONT_LARGER,
        ids::SETTINGS_LISTEN,
        ids::SETTINGS_LEAVE,
        ids::SETTINGS_COUNT,
    ] {
        let Some(stands) = bounds(cx, control) else {
            continue;
        };
        assert!(
            stands.left() >= page.left() + px(150.) && stands.right() <= page.right() - px(8.),
            "{control} {stands:?} in {page:?}"
        );
    }
    let last = *shown(cx).last().unwrap();
    let way = bounds(cx, last.way()).unwrap();
    assert!(
        way.bottom() <= index.bottom(),
        "every way stands in the list"
    );
    frame(cx);
}
