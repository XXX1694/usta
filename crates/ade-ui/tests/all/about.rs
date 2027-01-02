use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Cause, Project, TaskSession, Trouble};
use ade_release::Fault;
use ade_ui::release::{self, Hands, Heard, Way};
use ade_ui::shortcuts::ShowAbout;
use ade_ui::{ids, layout_memory, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::bind;
use crate::support::settings::click;
use crate::support::{cockpit, feed, frame, open, open_session, wait_until, world};

const NEWER: &str = r#"{"tag_name":"v0.3.0-beta.41","html_url":"https://example.com"}"#;
const OLDER: &str = r#"{"tag_name":"v0.2.0-beta.31","html_url":"https://example.com"}"#;
const TWO_LOOKS: Duration = Duration::from_secs(2 * 60 * 60);
const SECRETS: [&str; 9] = [
    "anna",
    "secret-shop",
    "/Users",
    "payroll",
    "sk-ant",
    "hunter2",
    "total_of",
    "example.com",
    "toolu_",
];

fn is_on_the_page(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn told(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        let told = window.try_find(ids::REPORT_TOLD);
        told.and_then(|told| told.label().map(str::to_owned))
            .unwrap_or_default()
    })
}

fn copied(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| cx.read_from_clipboard()?.text())
}

#[gpui_kit::test]
fn the_details_name_versions_and_states_and_nothing_of_the_person(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let shop = Project::new("secret-shop", "/Users/anna/work/secret-shop");
    let mut session = TaskSession::new(
        "Fix payroll for anna",
        "total_of_anna = 42, the key is sk-ant-api03-hunter2",
        shop.root.clone(),
    )
    .with_project(shop.id)
    .with_agent_status(AgentStatus::NeedsYou);
    session.branch = Some("anna/payroll".to_owned());
    session.activity = Some("Reading /Users/anna/.env".to_owned());
    session.attention = Some("Allow Bash: mail anna@example.com".to_owned());
    session.trouble = Some(
        Trouble::new(Cause::Unknown)
            .with_code("cannot open /Users/anna/.env for anna@example.com with sk-ant-hunter2")
            .with_words("toolu_01 failed for anna"),
    );
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(shop)),
            BusEvent::Session(Arc::new(session.clone())),
        ],
    );
    open_session(&shell, cx, session.id);
    cx.update(|window, cx| window.dispatch_action(Box::new(ShowAbout), cx));
    wait_until(cx, "the details to be read", |cx| {
        told(cx).contains("macOS")
    });
    let shown = told(cx);
    click(ids::REPORT_COPY, cx);
    let told = copied(cx).expect("the details are copied");
    assert_eq!(shown, told, "what is shown is what is copied");
    assert_eq!(cx.opened_url(), None, "a copy stays on this Mac");
    for secret in SECRETS {
        assert!(!told.contains(secret), "{secret} in {told}");
    }
    for state in [
        concat!("Usta ", env!("CARGO_PKG_VERSION")),
        "macOS",
        "Claude Code",
        "Projects: 1",
        "needs you: 1",
        "Trouble: Stopped, reason unknown",
    ] {
        assert!(told.contains(state), "{state} not in {told}");
    }
}

#[gpui_kit::test]
fn the_row_of_a_problem_in_settings_opens_the_report(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(4000.)));
    cockpit(&shell, cx).update(cx, |it, cx| it.show_settings(cx));
    frame(cx);
    assert!(!is_on_the_page(cx, ids::REPORT));
    click(ids::SETTINGS_VERSION, cx);
    assert!(is_on_the_page(cx, ids::REPORT));
}

fn at_rest(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let (shell, cx) = open(cx, None);
    let (_, _, _, mut events) = world();
    events.remove(1);
    feed(&shell, cx, events);
    cx
}

fn watched(here: &str, heard: Heard, cx: &mut VisualTestContext) -> Arc<AtomicUsize> {
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    let door: release::Door = Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        heard.clone()
    });
    let hands = Hands {
        finds: Arc::new(|| Way::Itself),
        brings: Arc::new(|_, _, _| Err(Fault::Damaged)),
        ..Hands::default()
    };
    cx.update(|_, cx| release::watch(here, Some("31"), door, hands, cx));
    passes(Duration::from_secs(2), cx);
    asked
}

fn passes(length: Duration, cx: &mut VisualTestContext) {
    let hour = Duration::from_secs(60 * 60);
    let mut left = length;
    while !left.is_zero() {
        let step = left.min(hour);
        cx.executor().advance_clock(step);
        cx.run_until_parked();
        left -= step;
    }
    frame(cx);
}

fn offers_a_newer_one(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    let spoken = cx.update(|window, _| {
        let cell = window.find(ids::BAR_VERSION);
        cell.label().map(ToString::to_string).unwrap_or_default()
    });
    spoken.ends_with("New version")
}

#[gpui_kit::test]
fn a_newer_usta_is_one_cell_of_the_bar(cx: &mut TestAppContext) {
    let cx = at_rest(cx);
    assert!(!offers_a_newer_one(cx));
    let asked = watched("0.2.0", Heard::Answer(NEWER.to_owned()), cx);
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    assert!(offers_a_newer_one(cx));
    click(ids::BAR_SETTINGS, cx);
    assert!(is_on_the_page(cx, ids::SETTINGS_RELEASE), "Settings too");
    assert_eq!(cx.opened_url(), None, "no page is opened");
}

#[gpui_kit::test]
fn the_same_or_an_older_version_says_nothing(cx: &mut TestAppContext) {
    let cx = at_rest(cx);
    watched("0.3.1", Heard::Answer(NEWER.to_owned()), cx);
    assert!(!offers_a_newer_one(cx));
}

#[gpui_kit::test]
fn github_is_asked_every_four_hours_and_never_when_it_is_switched_off(cx: &mut TestAppContext) {
    let cx = at_rest(cx);
    let asked = watched("0.2.0", Heard::Answer(NEWER.to_owned()), cx);
    passes(TWO_LOOKS, cx);
    assert_eq!(asked.load(Ordering::SeqCst), 1);

    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| {
            kept.release_asked_at = kept.release_asked_at.map(|at| at - 90_000);
        });
        prefs::change(cx, |prefs| prefs.look_for_releases = false);
    });
    passes(TWO_LOOKS, cx);
    assert_eq!(asked.load(Ordering::SeqCst), 1, "switched off");
    assert!(!offers_a_newer_one(cx));

    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.look_for_releases = true));
    passes(Duration::from_secs(60 * 60), cx);
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[gpui_kit::test]
fn every_start_asks_but_not_one_right_after_another(cx: &mut TestAppContext) {
    let cx = at_rest(cx);
    let first = watched("0.2.0", Heard::Answer(OLDER.to_owned()), cx);
    assert_eq!(first.load(Ordering::SeqCst), 1);
    assert!(!offers_a_newer_one(cx));

    let at_once = watched("0.2.0", Heard::Answer(NEWER.to_owned()), cx);
    assert_eq!(at_once.load(Ordering::SeqCst), 0, "asked a moment ago");
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| {
            kept.release_asked_at = kept.release_asked_at.map(|at| at - 3_600);
        });
    });
    let an_hour_later = watched("0.2.0", Heard::Answer(NEWER.to_owned()), cx);
    assert_eq!(an_hour_later.load(Ordering::SeqCst), 1);
    assert!(offers_a_newer_one(cx));
}

#[gpui_kit::test]
fn without_a_connection_usta_is_silent_and_tries_later(cx: &mut TestAppContext) {
    let cx = at_rest(cx);
    let asked = watched("0.2.0", Heard::Nobody, cx);
    assert!(!offers_a_newer_one(cx));
    passes(Duration::from_secs(60 * 60), cx);
    assert_eq!(asked.load(Ordering::SeqCst), 2);
    let kept = cx.update(|_, cx| layout_memory::current(cx));
    assert_eq!(kept.release_asked_at, None);
}
