use std::sync::Arc;

use ade_core::forge::{MendAsk, MendStand, Mending, Outcome, Wait, WhyOff};
use ade_core::{BusEvent, BusRecv, EventBus, TraceKind, TracePayload};
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::VisualTestContext;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;

use crate::support::forge::{Server, followed_on, pr_42};
use crate::support::review::Desk;
use crate::support::settings::click;
use crate::support::{frame, trace, wait_until};

fn all(cx: &mut VisualTestContext) -> String {
    frame(cx);
    cx.update(|window, _| {
        let drawn = texts(window);
        let said: Vec<&str> = drawn.iter().map(|text| text.text()).collect();
        said.join("\n")
    })
}

fn step(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx);
    cx.update(|window, _| {
        let step = window.try_find(ids::CHANGES_PR)?;
        step.label().map(str::to_owned)
    })
}

fn stands(desk: &Desk, stand: Option<MendStand>, cx: &mut VisualTestContext) {
    let pr = pr_42(&[]).id;
    let told = stand.map(|stand| Arc::new(Mending { pr, stand }));
    let told = BusRecv::Event(BusEvent::Mending(desk.session, told));
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.receive(vec![told], cx));
}

#[gpui_kit::test]
fn the_foot_says_which_try_it_is_and_why_it_stopped(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    let bus = EventBus::default();
    let mut asked = bus.subscribe();
    let (desk, _shell, cx) = followed_on(cx, &server, &bus);
    wait_until(cx, "the failed check", |cx| {
        all(cx).contains("PR 42: test failed")
    });
    assert!(
        cx.update(|window, _| window.try_find(ids::PR_LET_CLAUDE_FIX).is_none()),
        "without the host nobody would do it"
    );

    let fixes = MendStand::Fixes {
        nth: 2,
        checks: vec!["test".to_owned()],
    };
    stands(&desk, Some(fixes), cx);
    let told = all(cx);
    assert!(
        told.contains("PR 42: Claude fixes test, try 2 of 3"),
        "{told}"
    );
    assert_eq!(step(cx).as_deref(), Some("Stop fixing"));
    let in_the_list = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.pr_told(desk.session).unwrap().1);
    assert_eq!(in_the_list, "PR 42: fixing test, 2 of 3");
    click(ids::CHANGES_PR, cx);
    let ask = std::iter::from_fn(|| asked.try_recv()).find_map(|event| match event {
        BusRecv::Event(BusEvent::Mends(session, ask)) => Some((session, ask)),
        _ => None,
    });
    assert_eq!(ask, Some((desk.session, Arc::new(MendAsk::Off))));

    for (stand, words) in [
        (
            MendStand::Stopped(WhyOff::SameError),
            "Claude stopped fixing: the same error twice",
        ),
        (
            MendStand::Waits(Wait::PersonWorks),
            "Fixing waits while you work here",
        ),
    ] {
        stands(&desk, Some(stand), cx);
        let told = all(cx);
        assert!(told.contains("PR 42: test failed"), "{told}");
        assert!(told.contains(words), "{told}");
    }
    stands(&desk, None, cx);
    assert!(!all(cx).contains("Fixing"));
}

#[gpui_kit::test]
fn a_message_that_usta_sent_is_signed_and_mine_is_not(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    let (desk, _shell, cx) = followed_on(cx, &server, &EventBus::default());
    let says = |text: &str, cx: &mut VisualTestContext| {
        let session = desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.selected_session().cloned().unwrap()
        });
        let text = text.to_owned();
        let row = trace(&session, TraceKind::Prompt, &text);
        let row = row.with_payload(TracePayload::Text { text }).finished();
        let told = BusRecv::Event(BusEvent::Trace(Arc::new(row)));
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.receive(vec![told], cx));
    };
    let words = "The check \"test\" failed on PR 42 at 1a2b3c4. Find the cause and fix it.";
    let signed = "Sent by Usta: you let Claude fix PR 42";
    says(words, cx);
    assert!(!all(cx).contains(signed));
    says(&format!("{words} Commit and push when it is fixed."), cx);
    let told = all(cx);
    assert!(told.contains(signed), "{told}");
}
