#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext, point, px};
use support::{feed, frame, open, open_session, project, session, trace};

const WEB: &str = "https://example.com/docs/payments";
const LOCAL: &str = "file:///Applications/Notes.app";

fn says(of: &TaskSession, text: &str) -> TraceEvent {
    trace(of, TraceKind::Message, "said")
        .with_payload(TracePayload::Text {
            text: text.to_owned(),
        })
        .finished()
}

fn linked(address: &str) -> String {
    format!("[The whole payment flow is described on this long page]({address})")
}

fn click_the_start_of(message: &TraceEvent, cx: &mut VisualTestContext) {
    let shown = cx.update(|window, _| window.find(ids::timeline_event(message.id)).bounds());
    cx.simulate_click(
        point(shown.origin.x + px(40.), shown.origin.y + px(16.)),
        Modifiers::default(),
    );
    frame(cx);
}

#[gpui_kit::test]
fn a_link_in_agent_text_opens_only_a_web_address(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let checkout = project("checkout");
    let task = session(&checkout, "Describe the flow", AgentStatus::Working);
    let web = says(&task, &linked(WEB));
    let local = says(&task, &linked(LOCAL));
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(checkout.into()),
            BusEvent::Session(task.clone().into()),
            BusEvent::Trace(local.clone().into()),
            BusEvent::Trace(web.clone().into()),
        ],
    );
    open_session(&shell, cx, task.id);
    frame(cx);

    click_the_start_of(&local, cx);
    assert_eq!(cx.opened_url(), None);

    click_the_start_of(&web, cx);
    assert_eq!(cx.opened_url(), Some(WEB.to_owned()));
}

#[gpui_kit::test]
fn agent_text_with_markdown_takes_its_place_in_the_timeline(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let checkout = project("checkout");
    let task = session(&checkout, "Rename the type", AgentStatus::Working);
    let plain = says(&task, "Renamed the type.");
    let rich = says(
        &task,
        "## Done\n\n- renamed `Money` to **Amount**\n- kept the tests\n\n```rust\nfn total() -> Amount {}\n```\n\n![chart](https://example.com/chart.png)",
    );
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(checkout.into()),
            BusEvent::Session(task.clone().into()),
            BusEvent::Trace(plain.clone().into()),
            BusEvent::Trace(rich.clone().into()),
        ],
    );
    open_session(&shell, cx, task.id);
    frame(cx);

    let (one_line, several) = cx.update(|window, _| {
        (
            window.find(ids::timeline_event(plain.id)).bounds(),
            window.find(ids::timeline_event(rich.id)).bounds(),
        )
    });
    assert!(one_line.size.height > px(0.));
    assert!(several.size.height > one_line.size.height * 3.);
    assert!(several.origin.y >= one_line.origin.y + one_line.size.height);
}

#[gpui_kit::test]
fn a_long_answer_is_fully_laid_out_before_what_follows_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let checkout = project("checkout");
    let task = session(&checkout, "Explain the module", AgentStatus::Working);
    let mut answer = String::from("## What the module does\n\n");
    for part in 0..90 {
        answer.push_str(&format!(
            "- step {part} moves `total_{part}` into **the ledger** and checks the sum again\n"
        ));
    }
    assert!(answer.len() > 6_000);
    let long = says(&task, &answer);
    let after = says(&task, "That is all of it.");
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(checkout.into()),
            BusEvent::Session(task.clone().into()),
            BusEvent::Trace(long.clone().into()),
            BusEvent::Trace(after.clone().into()),
        ],
    );
    open_session(&shell, cx, task.id);
    for _ in 0..3 {
        frame(cx);
    }

    let (answered, next) = cx.update(|window, _| {
        (
            window.find(ids::timeline_event(long.id)).bounds(),
            window.find(ids::timeline_event(after.id)).bounds(),
        )
    });
    assert!(
        answered.size.height > px(1_200.),
        "90 list items take their height: {:?}",
        answered.size.height
    );
    assert!(next.origin.y >= answered.origin.y + answered.size.height);
}

#[gpui_kit::test]
fn markup_in_agent_text_is_shown_as_it_was_written(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let checkout = project("checkout");
    let task = session(&checkout, "Explain the page", AgentStatus::Working);
    let plain = says(&task, "The page has four paragraphs.");
    let marked = says(&task, "<p>one</p><p>two</p><p>three</p><p>four</p>");
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(checkout.into()),
            BusEvent::Session(task.clone().into()),
            BusEvent::Trace(plain.clone().into()),
            BusEvent::Trace(marked.clone().into()),
        ],
    );
    open_session(&shell, cx, task.id);
    frame(cx);

    let (one_line, written) = cx.update(|window, _| {
        (
            window.find(ids::timeline_event(plain.id)).bounds(),
            window.find(ids::timeline_event(marked.id)).bounds(),
        )
    });
    assert_eq!(written.size.height, one_line.size.height);
}
