use ade_ui::ids;
use ade_ui::shortcuts::ShowAbout;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::bind;
use crate::support::settings::click;
use crate::support::{feed, frame, open, wait_until, world};

const ISSUES: &str = "https://github.com/XXX1694/usta/issues/new";
const ROOMS: [(f32, f32); 2] = [(1440., 900.), (880., 640.)];

fn told(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        let told = window.try_find(ids::REPORT_TOLD);
        told.and_then(|told| told.label().map(str::to_owned))
            .unwrap_or_default()
    })
}

fn shows(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

fn asks(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.dispatch_action(Box::new(ShowAbout), cx));
    wait_until(cx, "the details to be read", |cx| {
        told(cx).contains("macOS")
    });
    frame(cx);
}

fn report(room: (f32, f32), cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.executor().allow_parking();
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.simulate_resize(size(px(room.0), px(room.1)));
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    asks(cx);
    cx
}

fn writes(text: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.input(text, cx));
    frame(cx);
}

fn copied(cx: &mut VisualTestContext) -> String {
    let text = cx.update(|_, cx| cx.read_from_clipboard()?.text());
    text.unwrap_or_default()
}

#[gpui_kit::test]
fn nothing_leaves_before_the_button_and_the_page_gets_no_text(cx: &mut TestAppContext) {
    let cx = report(ROOMS[0], cx);
    writes("The diff does not scroll.", cx);
    click(ids::report_drop("account"), cx);
    assert_eq!(cx.opened_url(), None);
    assert_eq!(copied(cx), "", "not even the clipboard is touched");

    let seen = told(cx);
    click(ids::REPORT_OPEN, cx);
    assert_eq!(
        cx.opened_url(),
        Some(ISSUES.to_owned()),
        "no word in the address"
    );
    assert_eq!(copied(cx), seen);
    assert!(seen.starts_with("The diff does not scroll.\n"));
    assert!(shows(cx, ids::REPORT_COPIED), "and the way on is told");
}

#[gpui_kit::test]
fn a_line_that_was_taken_out_does_not_go(cx: &mut TestAppContext) {
    let cx = report(ROOMS[0], cx);
    for (name, line) in [
        ("account", "Account:"),
        ("settings", "New sessions:"),
        ("sessions", "Projects:"),
    ] {
        assert!(told(cx).contains(line));
        click(ids::report_drop(name), cx);
        assert!(!told(cx).contains(line), "{line}");
    }
    assert!(told(cx).contains("Usta "), "the version stays");
    assert!(!shows(cx, ids::report_drop("versions")));
    click(ids::REPORT_PUT_BACK, cx);
    assert!(told(cx).contains("Account:"));
}

#[gpui_kit::test]
fn an_idea_takes_only_the_words_and_the_version(cx: &mut TestAppContext) {
    let cx = report(ROOMS[0], cx);
    writes("Show the weather.", cx);
    let tab = cx.update(|window, _| window.find(ids::REPORT_KIND).bounds());
    let idea = gpui_kit::point(tab.right() - px(12.), tab.center().y);
    cx.simulate_click(idea, gpui_kit::Modifiers::none());
    frame(cx);
    let told = told(cx);
    assert!(told.starts_with("Show the weather."));
    assert!(told.contains("Usta ") && told.contains("macOS"));
    for line in ["Account:", "New sessions:", "Projects:"] {
        assert!(!told.contains(line), "{line} in {told}");
    }
}

#[gpui_kit::test]
fn what_was_written_outlives_the_window_and_a_key_is_noticed(cx: &mut TestAppContext) {
    let cx = report(ROOMS[1], cx);
    writes("It says sk-ant-api03-abcdefghijklmnopqrstuvwxyz012345", cx);
    assert!(shows(cx, ids::REPORT_KEY), "it warns and forbids nothing");
    for id in [ids::REPORT_OPEN, ids::REPORT_COPY, ids::REPORT_CANCEL] {
        assert!(shows(cx, id), "{id} in a small window");
    }
    click(ids::REPORT_CANCEL, cx);
    assert!(cx.update(|window, cx| !window.has_active_dialog(cx)));
    asks(cx);
    assert!(told(cx).starts_with("It says sk-ant-"));
}

#[gpui_kit::test]
fn what_was_posted_is_not_offered_again(cx: &mut TestAppContext) {
    let cx = report(ROOMS[0], cx);
    writes("Show the weather.", cx);
    click(ids::report_drop("sessions"), cx);
    click(ids::REPORT_OPEN, cx);
    click(ids::REPORT_CANCEL, cx);
    asks(cx);
    let told = told(cx);
    assert!(!told.contains("weather"), "{told}");
    assert!(told.contains("Projects:"), "the next report is whole again");
}
