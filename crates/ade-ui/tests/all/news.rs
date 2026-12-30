use std::sync::Arc;
use std::time::Duration;

use ade_release::{Fault, Release};
use ade_ui::release::{self, Hands, Heard, Way};
use ade_ui::shortcuts::ShowVersions;
use ade_ui::{ids, layout_memory, news};
use ade_words as say;
use gpui_kit::base::test_support::texts;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};

use crate::support::keys::bind;
use crate::support::settings::click;
use crate::support::{frame, open};

fn starts(tag: &str, was_here: bool, cx: &mut VisualTestContext) -> bool {
    let here = Release::tagged(tag).unwrap();
    cx.update(|window, cx| news::show_once(&here, was_here, window, cx));
    frame(cx);
    cx.update(|window, _| window.try_find(ids::NEWS).is_some())
}

fn films(cx: &mut VisualTestContext) -> usize {
    let mut is_there =
        |name| cx.update(|window, _| window.try_find(ids::news_film(name)).is_some());
    ["feather", "first", "looks"]
        .into_iter()
        .filter(|name| is_there(name))
        .count()
}

#[gpui_kit::test]
fn what_is_new_is_shown_once_after_an_update(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    assert!(starts("v0.6.1-beta.31", true, cx));
    assert_eq!(films(cx), 3);
    assert!(!shows(ids::NEWS_MORE, cx), "one version hides nothing");
    click(ids::news_film("feather"), cx);
    click(ids::NEWS_DONE, cx);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    assert!(!starts("v0.6.1-beta.31", true, cx), "once is enough");
    assert!(!starts("v0.6.1-beta.32", true, cx), "nothing came with it");
}

fn shows(id: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(id).is_some())
}

fn listed(cx: &mut VisualTestContext) -> Vec<String> {
    let id: ElementId = ids::NEWS_REST.into();
    cx.update(|window, _| {
        let drawn = texts(window);
        let own = drawn.iter().filter(|text| text.path().contains(&id));
        own.map(|text| text.text().to_owned()).collect()
    })
}

#[gpui_kit::test]
fn an_update_over_many_versions_tells_three_and_opens_the_rest(cx: &mut TestAppContext) {
    for tongue in say::Tongue::ALL {
        let (_shell, cx) = open(cx, None);
        let _here = say::here(tongue);
        cx.update(|_, cx| layout_memory::change(cx, |kept| kept.release_seen = None));
        assert!(starts("v0.11.0-beta.38", true, cx));
        for first in ["line", "phone", "variants"] {
            let film = cx.update(|window, _| window.try_find(ids::news_film(first)).is_some());
            assert!(film, "{first}");
        }
        assert!(!shows(ids::NEWS_REST, cx), "closed until it is asked for");
        click(ids::NEWS_MORE, cx);
        assert!(shows(ids::NEWS_REST, cx));
        let told = listed(cx);
        assert_eq!(told.len(), 28, "fourteen names with their lines: {told:?}");
        let (oldest, newest) = (say::news::looks(), say::news::schedule());
        assert!(told.iter().any(|it| it == oldest), "{told:?}");
        assert!(told.iter().any(|it| it == newest), "{told:?}");
        assert!(!told.iter().any(|it| it == say::news::phone()));
        click(ids::NEWS_MORE, cx);
        cx.executor().advance_clock(Duration::from_secs(1));
        frame(cx);
        assert!(!shows(ids::NEWS_REST, cx), "and it folds again");
        click(ids::NEWS_DONE, cx);
    }
}

#[gpui_kit::test]
fn a_first_install_has_no_news(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    assert!(!starts("v0.6.1-beta.31", false, cx));
    let kept = cx.update(|_, cx| layout_memory::current(cx));
    assert_eq!(kept.release_seen.as_deref(), Some("0.6.1-beta.31"));
}

#[gpui_kit::test]
fn only_what_came_since_the_last_look_is_shown(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| {
            kept.release_seen = Some("0.6.0-beta.30".to_owned())
        });
    });
    assert!(starts("v0.6.1-beta.31", true, cx));
    assert_eq!(films(cx), 1);
}

#[gpui_kit::test]
fn about_shows_the_wing_and_the_keys_walk_along_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let hands = Hands {
        finds: Arc::new(|| Way::Itself),
        brings: Arc::new(|_, _, _| Err(Fault::Damaged)),
        ..Hands::default()
    };
    let door: release::Door = Arc::new(|| Heard::Nobody);
    cx.update(|_, cx| release::watch("0.6.0", Some("30"), door, hands, cx));
    cx.update(|window, cx| window.dispatch_action(Box::new(ShowVersions), cx));
    frame(cx);
    let called = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let found = window.find(ids::ABOUT_WING);
            found.label().map(ToString::to_string).unwrap_or_default()
        })
    };
    assert_eq!(called(cx), "Usta 0.6, 25 December");
    for (key, wanted) in [
        ("right", "Usta 0.6, 25 December"),
        ("left", "Usta 0.5.2, 25 December"),
        ("left", "Usta 0.5.1, 25 December"),
        ("right", "Usta 0.5.2, 25 December"),
    ] {
        cx.update(|window, cx| window.press(key, cx));
        frame(cx);
        assert_eq!(called(cx), wanted, "{key}");
    }
    click(ids::ABOUT_DONE, cx);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}
