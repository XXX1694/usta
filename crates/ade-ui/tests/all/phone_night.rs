use std::sync::Arc;

use ade_bridge::readiness::{Account, Method};
use ade_core::{
    BusEvent, Cost, Morning, Notice, Outcome, PhoneAsks, PhoneLack, Project, QueueDraft, QueueStep,
    QueuedTask, time,
};
use ade_ui::closed::as_in_a_release;
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::mac::{API_KEY, Mac, until};
use crate::support::{cockpit, feed, frame, open, project};

const VERSION: &str = "2.1.358 (Claude Code)";

fn task(project: &Project, text: &str, phone: Option<bool>) -> QueuedTask {
    let mut draft = QueueDraft::new(project.id, text);
    draft.phone = phone;
    QueuedTask::new(draft, 0, time::now())
}

fn shows(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.update(|window, _| window.try_find(id).is_some())
}

fn queue(shell: &Entity<Shell>, project: &Project, task: &QueuedTask, cx: &mut VisualTestContext) {
    let events = vec![
        BusEvent::Project(Arc::new(project.clone())),
        BusEvent::QueueTask(Arc::new(task.clone())),
    ];
    feed(shell, cx, events);
    frame(cx);
}

fn signed_in_with_a_key(
    mac: &Mac,
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
) -> Entity<Cockpit> {
    mac.install("bin", VERSION);
    mac.account("bin", API_KEY);
    let cockpit = mac.move_in(shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.offer_the_phone();
        cockpit.check_readiness(cx);
    });
    until(cx, "the account to be known", |cx| {
        let known =
            |cockpit: &Cockpit| cockpit.readiness().account == Account::SignedIn(Method::ApiKey);
        cockpit.read_with(cx, |cockpit, _| known(cockpit))
    });
    cockpit
}

#[gpui_kit::test]
fn the_queue_says_that_the_night_goes_without_the_phone_and_why(cx: &mut TestAppContext) {
    let (mac, harbor) = (Mac::new(), project("harbor_app"));
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = signed_in_with_a_key(&mac, &shell, cx);
    let mut receipts = task(&harbor, "Receipts", None);
    queue(&shell, &harbor, &receipts, cx);
    assert!(shows(cx, ids::QUEUE_STANDS));
    assert!(!shows(cx, ids::PHONE_NIGHT), "nobody asked for the phone");
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.queue_phone = true));
    frame(cx);
    assert!(shows(cx, ids::PHONE_NIGHT));
    cockpit.read_with(cx, |cockpit, cx| {
        let lack = cockpit.night_without_the_phone(cx);
        assert_eq!(lack, Some(PhoneLack::Key(None)));
    });
    receipts.phone = Some(false);
    queue(&shell, &harbor, &receipts, cx);
    assert!(!shows(cx, ids::PHONE_NIGHT), "the only task stays here");
}

#[gpui_kit::test]
fn only_a_task_that_differs_says_a_word_about_the_phone(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (usual, own) = (
        task(&harbor, "Receipts", None),
        task(&harbor, "Refund keys", Some(true)),
    );
    queue(&shell, &harbor, &usual, cx);
    queue(&shell, &harbor, &own, cx);
    let said = |cx: &mut VisualTestContext, task: &QueuedTask| {
        let line = ids::queue_task(task.id);
        cx.update(|window, _| {
            let line = window.try_find(line);
            line.and_then(|line| line.label().map(str::to_owned))
        })
        .unwrap_or_default()
    };
    assert!(
        said(cx, &own).contains("On the phone"),
        "{}",
        said(cx, &own)
    );
    assert!(!said(cx, &usual).contains("phone"));
}

#[gpui_kit::test]
fn the_morning_says_what_kept_the_phone_away(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let mut receipts = task(&harbor, "Receipts", Some(true));
    receipts.step = QueueStep::Done;
    receipts.ended_at = Some(time::now());
    queue(&shell, &harbor, &receipts, cx);
    let morning = Morning {
        task: receipts.id,
        outcome: Outcome::Proven,
        reason: None,
        proof: None,
        notices: vec![Notice::WithoutAPhone(PhoneLack::SignedOut)],
        cost: Cost::default(),
        made_at: time::now(),
        stretches: Vec::new(),
    };
    let told = ade_ui::queue::morning::notice(Some(&morning), 0).unwrap_or_default();
    assert!(told.contains("phone"), "{told}");
    let told = as_in_a_release(|| ade_ui::queue::morning::notice(Some(&morning), 0));
    assert_eq!(told, None);
}

#[gpui_kit::test]
fn both_choices_about_the_phone_stand_in_settings(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let settings = cockpit(&shell, cx);
    settings.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    let chosen = |cx: &mut VisualTestContext| {
        let now = cx.update(|_, cx| prefs::current(cx));
        (now.phone_asks, now.queue_phone)
    };
    assert_eq!(chosen(cx), (PhoneAsks::Held, false), "as it was");
    for id in [ids::SETTINGS_PHONE_ASKS, ids::SETTINGS_QUEUE_PHONE] {
        cx.update(|window, cx| window.click(id, cx));
        frame(cx);
    }
    assert_eq!(chosen(cx), (PhoneAsks::Shown, true));
}
