use ade_core::{BusEvent, Density, Prefs, TextSize, TraceKind};
use ade_ui::prefs::{self, Loaded};
use ade_ui::{Shell, demo, ids, look, shortcuts};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::mac::{Mac, until};
use crate::support::{cockpit, feed, frame, open, open_session, trace, world};

fn window(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|window, cx| {
        look::wear(look::usual(), false, cx);
        shortcuts::bind_keys(cx);
        shortcuts::bind_application(cx);
        shortcuts::bind(&shell, window, cx);
    });
    frame(cx);
    (shell, cx)
}

fn text(cx: &mut VisualTestContext) -> (u16, f32) {
    cx.update(|_, cx| {
        let size = prefs::current(cx).text_size.percent();
        (size, f32::from(cx.theme().font_size))
    })
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
    frame(cx);
}

#[gpui_kit::test]
fn the_keys_make_the_text_larger_and_smaller(cx: &mut TestAppContext) {
    let (_shell, cx) = window(cx);
    assert_eq!(text(cx), (100, 15.));
    press(cx, "cmd-=");
    press(cx, "cmd-+");
    assert_eq!(text(cx), (120, 18.));
    press(cx, "cmd-= cmd-= cmd-=");
    assert_eq!(text(cx), (130, 19.5), "it stops at the largest");
    press(cx, "cmd-0");
    assert_eq!(text(cx), (100, 15.));
    press(cx, "cmd-- cmd-- cmd--");
    assert_eq!(text(cx), (90, 13.5), "it stops at the smallest");
}

#[gpui_kit::test]
fn the_chosen_size_is_there_after_a_restart(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("settings.json");
    Prefs {
        text_size: TextSize::nearest(120),
        ..Prefs::default()
    }
    .save(&file)
    .unwrap();
    let (_shell, cx) = window(cx);
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file)), cx));
    frame(cx);
    assert_eq!(text(cx), (120, 18.));
}

type Places = [Bounds<Pixels>; 2];

fn two_messages(
    cx: &mut TestAppContext,
) -> (
    impl Fn(&mut VisualTestContext) -> Places,
    &mut VisualTestContext,
) {
    let (_, working, _, mut events) = world();
    let rows = [
        trace(
            &working,
            TraceKind::Message,
            "The header stays in its place.",
        )
        .finished(),
        trace(&working, TraceKind::Message, "The list goes under it.").finished(),
    ];
    let keys = rows.each_ref().map(|row| row.id);
    events.extend(rows.map(|row| BusEvent::Trace(row.into())));
    let (shell, cx) = window(cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    feed(&shell, cx, events);
    open_session(&shell, cx, working.id);
    let places = move |cx: &mut VisualTestContext| {
        cx.update(|window, _| keys.map(|key| window.find(ids::timeline_event(key)).bounds()))
    };
    (places, cx)
}

#[gpui_kit::test]
fn rows_take_the_height_of_the_new_text_and_none_lies_on_another(cx: &mut TestAppContext) {
    let (places, cx) = two_messages(cx);
    let before = places(cx);
    press(cx, "cmd-= cmd-= cmd-=");
    let [first, second] = places(cx);
    assert!(first.size.height > before[0].size.height * 1.2, "{first:?}");
    assert!(second.top() >= first.bottom(), "{first:?} {second:?}");
    press(cx, "cmd-0");
    assert_eq!(places(cx), before);
}

#[gpui_kit::test]
fn the_chosen_density_is_there_after_a_restart(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("settings.json");
    Prefs {
        density: Density::Tight,
        ..Prefs::default()
    }
    .save(&file)
    .unwrap();
    let (places, cx) = two_messages(cx);
    let between = |cx: &mut VisualTestContext| {
        let [first, second] = places(cx);
        second.top() - first.top()
    };
    let usual = between(cx);
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file)), cx));
    frame(cx);
    let tight = between(cx);
    assert!(tight < usual, "{tight:?} {usual:?}");
}

#[gpui_kit::test]
fn the_density_moves_the_rows_and_leaves_the_letters(cx: &mut TestAppContext) {
    let (places, cx) = two_messages(cx);
    let (usual, letters) = (places(cx), text(cx));
    let step = |density: Density, cx: &mut VisualTestContext| {
        cx.update(|_, cx| prefs::change(cx, |prefs| prefs.density = density));
        frame(cx);
        assert_eq!(text(cx), letters);
        let [first, second] = places(cx);
        assert!(second.top() >= first.bottom(), "{first:?} {second:?}");
        second.top() - first.top()
    };
    let (roomy, tight) = (step(Density::Roomy, cx), step(Density::Tight, cx));
    let between = usual[1].top() - usual[0].top();
    assert!(
        tight < between && between < roomy,
        "{tight:?} {between:?} {roomy:?}"
    );
    assert_eq!(step(Density::Usual, cx), between);
}

#[gpui_kit::test]
fn the_largest_text_keeps_dialogs_inside_the_smallest_window(cx: &mut TestAppContext) {
    let (shell, cx) = window(cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    press(cx, "cmd-= cmd-= cmd-=");
    press(cx, "cmd-k");
    let palette = cx.update(|window, _| window.find(ids::PALETTE).bounds());
    assert!(
        palette.left() >= px(24.) && palette.right() <= px(856.),
        "{palette:?}"
    );
    press(cx, "escape");
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    cx.update(|window, _| {
        for id in [ids::SETTINGS_TEXT_SMALLER, ids::SETTINGS_TEXT_LARGER] {
            let at = window.find(id).bounds();
            assert!(
                at.right() <= px(880.) && at.size.width > px(0.),
                "{id}: {at:?}"
            );
        }
    });
}

#[gpui_kit::test]
fn the_panel_is_never_narrower_than_its_words(cx: &mut TestAppContext) {
    let (shell, cx) = window(cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.size_panel(px(320.), cx));
    frame(cx);
    let panel =
        |cx: &mut VisualTestContext| cockpit.read_with(cx, |cockpit, _| cockpit.panel_width());
    assert_eq!(panel(cx), px(320.));
    press(cx, "cmd-= cmd-= cmd-=");
    assert_eq!(panel(cx), px(369.));
    press(cx, "cmd-0");
    assert_eq!(panel(cx), px(320.), "the person's own width is back");
    press(cx, "cmd-= cmd-= cmd-=");
    cockpit.update(cx, |cockpit, cx| cockpit.size_panel(px(420.), cx));
    press(cx, "cmd-0");
    assert_eq!(panel(cx), px(420.), "a width chosen meanwhile stays");
}

#[gpui_kit::test]
fn the_first_launch_fits_the_smallest_window_with_the_largest_text(cx: &mut TestAppContext) {
    let mac = Mac::new();
    cx.update(|cx| demo::open_through(|| Ok(()), cx));
    let (shell, cx) = window(cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    let cockpit = mac.move_in(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    until(cx, "the first look", |cx| {
        cockpit.read_with(cx, |cockpit, _| !cockpit.is_checking_readiness())
    });
    press(cx, "cmd-= cmd-= cmd-=");
    let shown = [
        ids::WELCOME_TITLE,
        ids::WELCOME_INSTALL,
        ids::WELCOME_PATH,
        ids::WELCOME_DEMO,
    ];
    let places = cx.update(|window, _| shown.map(|id| window.find(id).bounds()));
    for pair in places.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top(), "{places:?}");
    }
    assert!(
        places[0].top() >= px(0.) && places[3].bottom() <= px(640.),
        "{places:?}"
    );
}
