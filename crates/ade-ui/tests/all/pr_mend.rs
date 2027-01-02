use std::path::Path;
use std::sync::Arc;

use ade_core::forge::{MendAsk, MendStand, Mending, Outcome, Wait, WhyOff};
use ade_core::{
    BusEvent, BusRecv, BusSubscription, EventBus, EventId, SessionId, TraceKind, TracePayload,
    WindowId,
};
use ade_host::{Link, Place};
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::VisualTestContext;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use tokio::runtime::Runtime;

use crate::support::forge::{Server, followed_on, pr_42};
use crate::support::review::Desk;
use crate::support::settings::click;
use crate::support::{frame, trace, wait_until};

const LOG: &[u8] = b"test\tflutter test\t2026-12-24T17:42:42.1Z ##[error]Some tests failed.\n";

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
    let pr = pr_42(&[]);
    let told = stand.map(|stand| {
        Arc::new(Mending {
            pr: pr.id,
            head: Some(pr.head),
            stand,
        })
    });
    let told = BusRecv::Event(BusEvent::Mending(desk.session, told));
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.receive(vec![told], cx));
}

fn what_was_asked(asked: &mut BusSubscription) -> Option<(SessionId, Arc<MendAsk>)> {
    std::iter::from_fn(|| asked.try_recv()).find_map(|event| match event {
        BusRecv::Event(BusEvent::Mends(session, ask)) => Some((session, ask)),
        _ => None,
    })
}

fn at_a_host(
    desk: &Desk,
    (runtime, folder, bus): (&Runtime, &Path, &EventBus),
    cx: &mut VisualTestContext,
) {
    let link = Link::begins(
        runtime.handle(),
        Place::of(folder),
        "/nowhere/usta-host".into(),
        WindowId::new(),
        Some(bus),
    );
    desk.cockpit
        .update(cx, |it, cx| it.write_at_the_host(Arc::new(link), cx));
}

fn offers(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(ids::PR_LET_CLAUDE_FIX).is_some())
}

#[gpui_kit::test]
fn with_a_host_claude_may_fix_it_after_one_question(cx: &mut TestAppContext) {
    let runtime = Runtime::new().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    let bus = EventBus::default();
    let mut asked = bus.subscribe();
    *server.log.lock().unwrap() = LOG.to_vec();
    let (desk, _shell, cx) = followed_on(cx, &server, &bus);
    at_a_host(&desk, (&runtime, folder.path(), &bus), cx);
    wait_until(cx, "the offer under the log", offers);

    click(ids::PR_LET_CLAUDE_FIX, cx);
    frame(cx);
    cx.update(|window, _| {
        let answer = window.find(ids::QUESTION_ANSWER);
        assert_eq!(answer.label(), Some("Let Claude fix them"));
    });
    let told = ade_words::pr::claude_fixes_how();
    for words in [
        "Once the checks pass, the count starts anew.",
        "It uses your plan limit. Comments are never sent.",
        "Other programs may write in the log too",
    ] {
        assert!(told.contains(words), "{words} in {told}");
    }
    assert_eq!(what_was_asked(&mut asked), None, "it asks first");
    click(ids::QUESTION_ANSWER, cx);
    frame(cx);
    let on = MendAsk::On(pr_42(&[]).id);
    assert_eq!(
        what_was_asked(&mut asked),
        Some((desk.session, Arc::new(on)))
    );

    stands(&desk, Some(MendStand::Armed), cx);
    assert!(!offers(cx), "it is on already");
    stands(&desk, Some(MendStand::Stopped(WhyOff::Person)), cx);
    assert!(offers(cx), "and may be asked for again");
}

#[gpui_kit::test]
fn the_foot_says_which_try_it_is_and_why_it_stopped(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    let bus = EventBus::default();
    let mut asked = bus.subscribe();
    let (desk, _shell, cx) = followed_on(cx, &server, &bus);
    wait_until(cx, "the failed check", |cx| {
        all(cx).contains("Check test failed")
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
    let off = (desk.session, Arc::new(MendAsk::Off));
    assert_eq!(what_was_asked(&mut asked), Some(off));

    for (stand, words) in [
        (
            MendStand::Stopped(WhyOff::SameError),
            "Claude stopped fixing: the same error twice",
        ),
        (
            MendStand::Stopped(WhyOff::NoCommit),
            "Claude stopped fixing: it committed nothing",
        ),
        (
            MendStand::Waits(Wait::InTheChat),
            "Fixing waits for you in the chat",
        ),
        (
            MendStand::Waits(Wait::NoLog),
            "Fixing waits for the log of the failed check",
        ),
        (
            MendStand::Waits(Wait::PersonWorks),
            "Fixing waits while you work here",
        ),
    ] {
        stands(&desk, Some(stand), cx);
        let told = all(cx);
        assert!(told.contains("Check test failed"), "{told}");
        assert!(told.contains(words), "{told}");
    }
    stands(&desk, Some(MendStand::Waits(Wait::NoAgent)), cx);
    let in_the_list = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.pr_told(desk.session).unwrap());
    let (mood, line) = in_the_list;
    assert_eq!(line, "PR 42: test failed", "nobody fixes");
    assert_eq!(format!("{mood:?}"), "NeedsYou", "the list calls the person");
    stands(&desk, None, cx);
    assert!(!all(cx).contains("Fixing"));
}

#[gpui_kit::test]
fn a_message_that_usta_sent_is_signed_and_mine_is_not(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    let (desk, _shell, cx) = followed_on(cx, &server, &EventBus::default());
    let says = |text: &str, cx: &mut VisualTestContext| -> EventId {
        let session = desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.selected_session().cloned().unwrap()
        });
        let text = text.to_owned();
        let row = trace(&session, TraceKind::Prompt, &text);
        let row = row.with_payload(TracePayload::Text { text }).finished();
        let id = row.id;
        let told = BusRecv::Event(BusEvent::Trace(Arc::new(row)));
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.receive(vec![told], cx));
        id
    };
    let pr = pr_42(&[]);
    let mine = "The check \"test\" failed on PR 42 at 1a2b3c4. Find the cause and fix it.";
    let of_usta = ade_forge::asks::to_mend(&pr.id, &pr.head, &["test"]);
    let signed = "Sent by Usta: you let Claude fix PR 42";
    says(mine, cx);
    assert!(!all(cx).contains(signed));
    let row = says(&of_usta, cx);
    let told = all(cx);
    assert!(told.contains(signed), "{told}");
    let stops = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::prompt_stops(row)).is_some())
    };
    assert!(!stops(cx), "nothing goes on");
    let fixes = MendStand::Fixes {
        nth: 1,
        checks: vec!["test".to_owned()],
    };
    stands(&desk, Some(fixes), cx);
    assert!(stops(cx), "it is stopped where it is told");
}

#[gpui_kit::test]
fn a_reason_stands_until_the_next_commit(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    let (desk, _shell, cx) = followed_on(cx, &server, &EventBus::default());
    wait_until(cx, "the failed check", |cx| {
        all(cx).contains("Check test failed")
    });
    let reason = "Claude stopped fixing: 3 tries, still failing";
    stands(&desk, Some(MendStand::Stopped(WhyOff::ThreeTries)), cx);
    assert!(all(cx).contains(reason));
    let known = desk.cockpit.read_with(cx, |cockpit, _| {
        cockpit.pr_of(desk.session).unwrap().clone()
    });
    let mut newer = ade_core::forge::Followed::clone(&known);
    if let Some(seen) = &mut newer.seen {
        seen.head = "99fe12".to_owned();
    }
    let told = BusRecv::Event(BusEvent::Forge(desk.session, Some(Arc::new(newer))));
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.receive(vec![told], cx));
    assert!(!all(cx).contains(reason), "a new commit is a new story");
}

#[gpui_kit::test]
fn green_checks_are_ready_to_merge_before_the_host_has_heard_of_them(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = followed_on(cx, &server, &EventBus::default());
    let fixes = MendStand::Fixes {
        nth: 1,
        checks: vec!["test".to_owned()],
    };
    stands(&desk, Some(fixes), cx);
    wait_until(cx, "the way to merge", |cx| {
        step(cx).as_deref() == Some("Merge")
    });
    assert!(!all(cx).contains("Claude fixes"));
}

#[gpui_kit::test]
fn a_check_without_a_log_is_not_offered_to_be_mended(cx: &mut TestAppContext) {
    let runtime = Runtime::new().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    let bus = EventBus::default();
    let (desk, _shell, cx) = followed_on(cx, &server, &bus);
    at_a_host(&desk, (&runtime, folder.path(), &bus), cx);
    wait_until(cx, "the word that there is no log", |cx| {
        all(cx).contains("GitHub kept no log")
    });
    assert!(!offers(cx), "there is nothing to give");
}
