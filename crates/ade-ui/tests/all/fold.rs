use crate::support::island;
use crate::support::pointer::bounds;
use crate::support::{self, cockpit, feed, frame, open, open_session, world};
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Pixels, TestAppContext, VisualTestContext, px, size};

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.update(|window, cx| window.press(keys, cx));
    frame(cx);
}

#[gpui_kit::test]
fn a_narrow_window_keeps_the_panel_and_the_projects_come_over_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    let handle = shell.clone();
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&handle, window, cx);
    });
    let cockpit = cockpit(&shell, cx);
    support::open_session(&shell, cx, running.id);
    let fit = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            (cockpit.projects_open(), cockpit.panel_shown())
        })
    };

    cx.simulate_resize(size(px(1440.), px(900.)));
    frame(cx);
    assert_eq!(fit(cx), (false, true));

    cx.simulate_resize(size(px(1000.), px(700.)));
    frame(cx);
    assert_eq!(fit(cx), (false, true), "the panel keeps its room");
    let chat = bounds(cx, ids::SESSION_HEAD).unwrap();

    press(cx, "cmd-b");
    assert_eq!(fit(cx), (true, true), "the projects push nothing out");
    let over = bounds(cx, ids::PROJECTS_POPOVER).unwrap();
    assert_eq!(over.size.width, px(300.));
    assert_eq!(
        bounds(cx, ids::SESSION_HEAD).unwrap(),
        chat,
        "the chat stays"
    );

    press(cx, "cmd-j");
    assert_eq!(fit(cx), (true, false), "cmd-j is still the panel's");

    press(cx, "cmd-b");
    assert_eq!(fit(cx), (false, false), "and cmd-b sends the projects away");
    cx.update(|window, _| {
        assert!(window.try_find(ids::PROJECTS_POPOVER).is_none());
        assert!(window.try_find(ids::STRIP_PROJECTS).is_some());
    });
}

fn session(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    (shell, cx)
}

fn columns(wide: f32, high: f32, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
    cx.simulate_resize(size(px(wide), px(high)));
    for _ in 0..4 {
        frame(cx);
    }
    let width = |cx: &mut VisualTestContext, id: &'static str| bounds(cx, id).unwrap().size.width;
    (width(cx, ids::SESSION_HEAD), width(cx, ids::PANEL_HEAD))
}

#[gpui_kit::test]
fn the_panel_gives_way_before_the_chat_gets_too_narrow(cx: &mut TestAppContext) {
    let (shell, cx) = session(cx);
    let (_, wide) = columns(1440., 900., cx);
    assert_eq!(wide, px(480. - island::at_the_side(1440.)));
    let (chat, panel) = columns(880., 640., cx);
    let least = px(440. - island::at_the_side(880.));
    assert_eq!(
        least,
        px(430.),
        "a column of 440 gives 8 to the edge and 2 to the gap"
    );
    assert!(chat >= least, "{chat:?}");
    assert!(panel >= px(430.), "{panel:?}");
    let (_, again) = columns(1440., 900., cx);
    assert_eq!(again, wide, "the width the person knows comes back");
    let kept = cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.fit_widths().panel);
    assert_eq!(kept, px(480.), "the column keeps what the person chose");
}

#[gpui_kit::test]
fn a_panel_first_opened_in_a_small_window_grows_with_it(cx: &mut TestAppContext) {
    let (_, cx) = session(cx);
    let (chat, _) = columns(880., 640., cx);
    assert!(chat >= px(440. - island::at_the_side(880.)), "{chat:?}");
    let (_, panel) = columns(1440., 900., cx);
    assert_eq!(panel, px(480. - island::at_the_side(1440.)));
}
