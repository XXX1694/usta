use ade_ui::ids;
use ade_ui::shortcuts::ShowAbout;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::bind;
use crate::support::settings::click;
use crate::support::{feed, frame, open, wait_until, world};

const IDEA: usize = 1;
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

fn opened_form(cx: &mut VisualTestContext) -> (String, String) {
    let address = cx.opened_url().expect("a page was opened");
    let asked = address.strip_prefix(ISSUES).expect("it is the form");
    let asked = asked.strip_prefix('?').expect("it is filled in");
    let of = |name: &str| {
        let part = asked.split('&').find_map(|part| part.strip_prefix(name));
        spelled_out(part.unwrap_or_default())
    };
    (of("title="), of("body="))
}

fn spelled_out(part: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = part.bytes();
    while let Some(byte) = rest.next() {
        bytes.push(match byte {
            b'%' => {
                let code: Vec<u8> = rest.by_ref().take(2).collect();
                u8::from_str_radix(std::str::from_utf8(&code).unwrap(), 16).unwrap()
            }
            plain => plain,
        });
    }
    String::from_utf8(bytes).unwrap()
}

#[gpui_kit::test]
fn nothing_leaves_before_the_button_and_the_form_gets_what_was_seen(cx: &mut TestAppContext) {
    let cx = report(ROOMS[0], cx);
    writes("The diff does not scroll.", cx);
    click(ids::report_drop("account"), cx);
    assert_eq!(cx.opened_url(), None);

    let seen = told(cx);
    click(ids::REPORT_OPEN, cx);
    let (title, body) = opened_form(cx);
    assert_eq!(title, "The diff does not scroll.");
    assert_eq!(body, seen);
    assert!(seen.starts_with("The diff does not scroll.\n"));
    assert!(!seen.contains("Account:"));
    assert_eq!(copied(cx), "", "the clipboard stays the person's");
    assert!(shows(cx, ids::REPORT_COPIED), "and the way on is told");
}

#[gpui_kit::test]
fn the_form_holds_no_key_and_no_home(cx: &mut TestAppContext) {
    let cx = report(ROOMS[0], cx);
    let words =
        "It fell in /Users/anna/work/app with sk-ant-api03-abcdefghijklmnopqrstuvwxyz012345";
    writes(words, cx);
    click(ids::REPORT_OPEN, cx);
    let address = cx.opened_url().unwrap();
    assert!(!address.contains("anna") && !address.contains("sk-ant"));
    let (title, body) = opened_form(cx);
    assert_eq!(title, "It fell in ~/work/app with •••");
    assert!(body.starts_with(&title), "{body}");
}

#[gpui_kit::test]
fn a_text_too_long_for_the_form_is_copied(cx: &mut TestAppContext) {
    let cx = report(ROOMS[0], cx);
    writes(&"It does not scroll. ".repeat(500), cx);
    let seen = told(cx);
    click(ids::REPORT_OPEN, cx);
    assert_eq!(cx.opened_url().as_deref(), Some(ISSUES));
    assert_eq!(copied(cx), seen);
    assert!(shows(cx, ids::REPORT_COPIED));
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
    cx.update(|window, cx| window.within(ids::REPORT_KIND).click(IDEA, cx));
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
    assert!(told(cx).starts_with("It says •••\n"), "it goes hidden");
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
