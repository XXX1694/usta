use ade_core::{Guest, QueueDo, QueueDraft, RoutineDays, RoutineDo, RoutineDraft, Store};
use ade_ui::prefs;
use ade_ui::quit::{self, Why};
use chrono::NaiveTime;

use super::*;
use crate::far_leaving::{an_agent, lives};
use crate::leaving::with_a_store_that_refuses;
use crate::quit_system::asked;
use crate::support::stored::{Stand as There, stand_at_a_host};
use crate::support::{session, wait_until};

fn quits(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    let cockpit = cockpit(shell, cx);
    cx.update(|window, cx| quit::request(&cockpit, window, cx));
    passes(1, cx);
}

fn at_a_host(there: &There, cx: &mut VisualTestContext) {
    cx.update(|_, cx| quit::agents_live_at(there.host.clone().unwrap(), cx));
}

#[gpui_kit::test]
fn what_is_ready_goes_in_when_usta_is_closed(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    quits(&shell, cx);
    assert!(!asks(cx), "without a question");
    assert_eq!(stand.left(), 1);
    assert_eq!(stand.begun(), 0, "and nothing opens by itself");
    let kept = cx.update(|_, cx| layout_memory::current(cx));
    assert_eq!(kept.release_left.as_deref(), Some("0.3.0-beta.41"));
}

#[gpui_kit::test]
fn later_does_not_keep_it_from_going_in(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    bind(&shell, cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    cx.update(|window, cx| window.dispatch_action(Box::new(LookForUpdate), cx));
    cx.run_until_parked();
    click(ids::QUESTION_OTHER, cx);
    assert!(!offers(cx));
    quits(&shell, cx);
    assert_eq!(stand.left(), 1);
}

#[gpui_kit::test]
fn with_the_switch_off_a_quit_is_only_a_quit(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    click(ids::BAR_VERSION, cx);
    assert_eq!(label(ids::BAR_VERSION, cx), "Usta 0.3 is ready");
    quits(&shell, cx);
    assert_eq!((stand.left(), stand.begun()), (0, 0));
}

#[gpui_kit::test]
fn a_version_that_was_refused_does_not_go_in_at_a_quit(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| kept.release_refused.clone_from(&kept.release));
    });
    quits(&shell, cx);
    assert_eq!(stand.left(), 0);
}

#[gpui_kit::test]
fn the_dock_is_a_quit_like_any_other_and_the_end_of_the_day_is_not(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    for why in [Why::LogOut, Why::Restart, Why::ShutDown] {
        assert_eq!(asked(&shell, why, cx).get(), Some(true));
        assert_eq!(stand.left(), 0, "{why:?} has no time for it");
    }
    assert_eq!(asked(&shell, Why::Asked, cx).get(), Some(true));
    assert_eq!(stand.left(), 1);
}

#[gpui_kit::test]
fn an_agent_that_goes_on_without_the_window_keeps_the_old_one(cx: &mut TestAppContext) {
    let (there, cx) = stand_at_a_host(cx);
    there.opens(cx);
    let (_, process) = an_agent(&there, true, cx);
    at_a_host(&there, cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    quits(&there.shell, cx);
    assert!(asks(cx));
    click(ids::QUESTION_ANSWER, cx);
    passes(8, cx);
    assert_eq!(stand.left(), 0, "another time");
    assert!(lives(&process));

    quits(&there.shell, cx);
    click(ids::QUESTION_OTHER, cx);
    wait_until(cx, "the new one to go in", |cx| {
        passes(1, cx);
        stand.left() == 1
    });
    assert!(!lives(&process), "only when everybody was stopped");
}

#[gpui_kit::test]
fn an_idle_agent_is_stopped_first(cx: &mut TestAppContext) {
    let (there, cx) = stand_at_a_host(cx);
    there.opens(cx);
    let (_, process) = an_agent(&there, false, cx);
    at_a_host(&there, cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    quits(&there.shell, cx);
    assert!(!asks(cx));
    wait_until(cx, "the new one to go in", |_| stand.left() == 1);
    assert!(!lives(&process));
}

#[gpui_kit::test]
fn a_schedule_keeps_the_old_one(cx: &mut TestAppContext) {
    let (there, cx) = stand_at_a_host(cx);
    let shop = project("shop");
    let store = Store::open(&there.file()).unwrap();
    store.upsert_project(&shop).unwrap();
    there.opens(cx);
    let host = Arc::clone(there.host.as_ref().unwrap());
    let draft = RoutineDraft {
        task: QueueDraft::new(shop.id, "Check the dependencies"),
        days: RoutineDays::Every,
        clock: NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
    };
    there.cockpit.update(cx, |it, cx| {
        it.queue_lives_at(Arc::clone(&host), cx);
        it.tells_the_queue(QueueDo::Routine(RoutineDo::Add(draft)), cx);
    });
    wait_until(cx, "the schedule to stand", |cx| {
        let cockpit = &there.cockpit;
        cockpit.read_with(cx, |it, _| it.state().queue().has_a_schedule())
    });
    at_a_host(&there, cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    quits(&there.shell, cx);
    passes(8, cx);
    assert!(!asks(cx), "a schedule is no question at every end");
    assert!(host.are_all_left_working());
    assert_eq!(stand.left(), 0);
}

#[gpui_kit::test]
fn an_agent_without_a_terminal_keeps_the_old_one(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    cx.update(|_, cx| quit::plays_a_host(cx));
    let guest = session(&project("shop"), "Round the total", AgentStatus::Working)
        .with_guest(Guest::named("gemini", "Gemini CLI"));
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(guest))]);
    let stand = Stand::by_itself(Way::Itself, cx);
    quits(&shell, cx);
    passes(8, cx);
    assert_eq!(stand.left(), 0);
}

#[gpui_kit::test]
fn what_is_not_on_the_disk_yet_keeps_the_old_one(cx: &mut TestAppContext) {
    let scene = with_a_store_that_refuses();
    let (shell, cx) = at_home(cx);
    cx.executor().allow_parking();
    cx.update(|_, cx| quit::save_first(Arc::clone(&scene.stored), cx));
    wait_until(cx, "the trouble to be known", |_| {
        scene.stored.recorder.unsaved() == 1
    });
    let stand = Stand::by_itself(Way::Itself, cx);
    quits(&shell, cx);
    assert!(asks(cx), "a line of the chat may be lost");
    click(ids::QUESTION_ANSWER, cx);
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(40));
        passes(1, cx);
    }
    assert_eq!(stand.left(), 0);
    scene.runtime.shutdown_background();
}

#[gpui_kit::test]
fn who_switches_it_off_with_a_version_ready_keeps_the_button(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    let stand = Stand::by_itself(Way::Itself, cx);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.updates_itself = false));
    assert_eq!(label(ids::BAR_VERSION, cx), "Usta 0.3 is ready");
    quits(&shell, cx);
    assert_eq!(stand.left(), 0);
}
