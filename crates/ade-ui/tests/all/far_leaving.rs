use std::cell::Cell;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, Project, QueueDo, QueueDraft, QueueNews, QueueReason, QueueStep,
    QueuedTask, RoutineDays, RoutineDo, RoutineDraft, SessionId, Store, TaskAfter, time,
};
use ade_ui::cockpit::Cockpit;
use ade_ui::ids;
use ade_ui::quit::{self, Holding, Staying, Why};
use chrono::NaiveTime;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext};

use crate::far_reopen::{begins_a_turn, ends_its_turn, starts_an_agent};
use crate::quit_system::{asked, told};
use crate::support::pointer::bounds;
use crate::support::settings::click;
use crate::support::stored::{Stand, stand_at_a_host, the_next_window};
use crate::support::wakeups::{live_for, nudge};
use crate::support::{agent_screen, feed, frame, project, session, use_fake_agent, wait_until};

const LONG_AFTER: Duration = Duration::from_secs(2);

pub fn an_agent(stand: &Stand, works: bool, cx: &mut VisualTestContext) -> (SessionId, String) {
    let folder = stand.folder.path().join("agent");
    std::fs::create_dir_all(&folder).unwrap();
    let agent = use_fake_agent(&stand.shell, &folder, cx);
    let id = match works {
        true => begins_a_turn(stand, cx),
        false => starts_an_agent(stand, cx),
    };
    wait_until(cx, "the agent to be ready", |cx| {
        agent_screen(&stand.shell, id, cx).contains("ready")
    });
    (id, agent.process())
}

pub fn lives(process: &str) -> bool {
    let told = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", process])
        .output();
    !told.unwrap().stdout.is_empty()
}

fn is_asked(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.has_active_dialog(cx))
}

fn asks_to_quit(stand: &Stand, cx: &mut VisualTestContext) -> bool {
    let left = cx.update(|window, cx| {
        quit::agents_live_at(stand.host.clone().unwrap(), cx);
        quit::request(&stand.cockpit, window, cx)
    });
    frame(cx);
    left
}

fn leaves(cx: &mut VisualTestContext) {
    let has_left = Rc::new(Cell::new(false));
    let tells = Rc::clone(&has_left);
    let ready = cx.update(|_, cx| quit::ready_to_leave(cx)).unwrap();
    cx.spawn(async move |_| {
        ready.await;
        tells.set(true);
    })
    .detach();
    wait_until(cx, "Usta to be ready to leave", |_| has_left.get());
}

#[gpui_kit::test]
fn agents_that_are_left_go_on_and_stopping_all_ends_them(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let (id, process) = an_agent(&stand, true, cx);
    assert!(!asks_to_quit(&stand, cx));
    assert!(is_asked(cx));
    click(ids::QUESTION_ANSWER, cx);
    leaves(cx);
    let reads = Store::open(&stand.file()).unwrap();
    let known = reads.session(id).unwrap().unwrap();
    assert_eq!(known.agent_status, AgentStatus::Working);
    assert!(lives(&process), "it goes on");

    assert!(!asks_to_quit(&stand, cx));
    click(ids::QUESTION_OTHER, cx);
    leaves(cx);
    wait_until(cx, "everything to be stopped", |_| {
        let known = reads.session(id).unwrap().unwrap();
        !known.is_active()
    });
    assert!(!lives(&process));
}

#[gpui_kit::test]
fn an_idle_agent_asks_nothing(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let (id, process) = an_agent(&stand, false, cx);
    asks_to_quit(&stand, cx);
    assert!(!is_asked(cx));
    leaves(cx);
    let reads = Store::open(&stand.file()).unwrap();
    wait_until(cx, "the agent to be stopped", |_| {
        !reads.session(id).unwrap().unwrap().is_active()
    });
    assert!(!lives(&process));
}

#[gpui_kit::test]
fn who_has_finished_is_only_let_go_when_everything_is_stopped(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let (id, process) = an_agent(&stand, true, cx);
    ends_its_turn(&stand, id, cx);
    asks_to_quit(&stand, cx);
    assert!(!is_asked(cx));
    leaves(cx);
    let terminals = stand.cockpit.read_with(cx, |it, _| it.terminals().clone());
    wait_until(cx, "the end of the agent to be told", |cx| {
        terminals.read_with(cx, |terminals, cx| terminals.running_in(id, cx) == 0)
    });
    assert!(!lives(&process));
    let reads = Store::open(&stand.file()).unwrap();
    wait_until(cx, "the agent to be let go", |_| {
        reads.session(id).unwrap().unwrap().was_let_go()
    });
    let trouble = stand.cockpit.read_with(cx, |cockpit, _| {
        cockpit.state().session(id).unwrap().trouble.clone()
    });
    assert_eq!(trouble, None, "nothing has stopped it but Usta");
}

#[test]
fn the_question_counts_what_goes_on() {
    let words = |working, asking, others| {
        let staying = Staying {
            working,
            in_a_turn: working.min(2),
            asking,
            others,
            queued: 0,
        };
        staying
            .words()
            .map(|(title, note, answer)| format!("{title}. {note} [{answer}]"))
    };
    let told = [
        (
            (3, 2, 1),
            Some(
                "3 agents are working. They go on without the window, and this Mac stays awake \
                 while they work. [Leave them working]",
            ),
        ),
        (
            (1, 0, 0),
            Some(
                "1 agent is working. It goes on without the window, and this Mac stays awake \
                 while it works. [Leave it working]",
            ),
        ),
        (
            (0, 2, 0),
            Some(
                "2 agents wait for you. Their questions stay until you answer. [Leave them working]",
            ),
        ),
        (
            (0, 1, 4),
            Some("1 agent waits for you. Its question stays until you answer. [Leave it working]"),
        ),
        (
            (0, 0, 2),
            Some(
                "2 terminals are still running. They go on without the window. [Leave them working]",
            ),
        ),
        ((0, 0, 0), None),
    ];
    for ((working, asking, others), expected) in told {
        assert_eq!(words(working, asking, others).as_deref(), expected);
    }
    for (queued, more) in [
        (1, "1 more task starts from the queue."),
        (5, "5 more tasks start from the queue."),
    ] {
        let staying = Staying {
            working: 2,
            queued,
            ..Staying::default()
        };
        let (_, note, _) = staying.words().unwrap();
        let told = format!("They go on without the window. {more} Stopping pauses the queue.");
        assert_eq!(note, told);
    }
    let left_behind = Staying {
        working: 1,
        ..Staying::default()
    };
    let (_, note, _) = left_behind.words().unwrap();
    assert_eq!(
        note, "It goes on without the window.",
        "only a command runs"
    );
}

pub fn somebody_works_behind_a_shut_history(
    cx: &mut TestAppContext,
) -> (Stand, String, &mut VisualTestContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let (_, process) = an_agent(&stand, true, cx);
    let host = stand.host.clone().unwrap();
    host.leaves_all_working();
    let (next, cx) = the_next_window(stand, cx);
    let host = next.host.clone().unwrap();
    wait_until(cx, "the link to know who lives there", |_| {
        host.living() == Some(1)
    });
    cx.update(|_, cx| quit::agents_live_at(host, cx));
    (next, process, cx)
}

#[gpui_kit::test]
fn the_mac_hears_of_who_works_behind_a_shut_history(cx: &mut TestAppContext) {
    let (next, process, cx) = somebody_works_behind_a_shut_history(cx);
    let answer = asked(&next.shell, Why::LogOut, cx);
    assert!(told(cx), "somebody works, so the Mac waits");
    click(ids::QUESTION_CANCEL, cx);
    wait_until(cx, "the Mac to hear a no", |_| answer.get() == Some(false));
    assert!(lives(&process));
}

#[gpui_kit::test]
fn a_window_without_its_history_does_not_stop_who_works(cx: &mut TestAppContext) {
    let (next, process, cx) = somebody_works_behind_a_shut_history(cx);
    assert!(!asks_to_quit(&next, cx), "somebody works, so it asks");
    assert!(is_asked(cx));
    click(ids::QUESTION_ANSWER, cx);
    assert!(cx.update(|_, cx| quit::ready_to_leave(cx)).is_none() || lives(&process));
    assert!(lives(&process), "it goes on");
}

#[gpui_kit::test]
fn a_queue_that_waits_is_not_stopped_without_a_word(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    let shop = project("shop");
    let store = Store::open(&stand.file()).unwrap();
    store.upsert_project(&shop).unwrap();
    stand.opens(cx);
    let host = stand.host.clone().unwrap();
    let mut draft = QueueDraft::new(shop.id, "Cover the exporter");
    draft.after = TaskAfter::Time(time::now() + chrono::TimeDelta::hours(3));
    stand.cockpit.update(cx, |it, cx| {
        it.queue_lives_at(host, cx);
        it.tells_the_queue(QueueDo::Add(draft), cx);
    });
    wait_until(cx, "the task to stand in the queue", |cx| {
        let queue = |it: &Cockpit| it.state().queue().waiting().count();
        stand.cockpit.read_with(cx, |it, _| queue(it)) == 1
    });
    assert!(!asks_to_quit(&stand, cx));
    assert!(is_asked(cx), "the queue has work for the night");
}

#[gpui_kit::test]
fn a_task_of_the_queue_nobody_opened_is_not_stopped_without_a_word(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let shop = project("shop");
    let mut at_work = session(&shop, "Watch the tide", AgentStatus::Working);
    let mut task = QueuedTask::new(QueueDraft::new(shop.id, "Watch the tide"), 0, time::now());
    task.session_id = Some(at_work.id);
    let mut tells = |step, status, cx: &mut VisualTestContext| {
        task.step = step;
        at_work.agent_status = status;
        at_work.touch();
        let told = vec![
            BusEvent::Project(Arc::new(shop.clone())),
            BusEvent::Session(Arc::new(at_work.clone())),
            BusEvent::QueueTask(Arc::new(task.clone())),
        ];
        feed(&stand.shell, cx, told);
    };
    let at_a_log_out = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| quit::parting_of(&stand.cockpit, Why::LogOut, cx))
    };
    for (step, status) in [
        (QueueStep::Starting, AgentStatus::Idle),
        (QueueStep::Working, AgentStatus::Working),
        (QueueStep::Checking, AgentStatus::Idle),
        (QueueStep::Asked, AgentStatus::NeedsYou),
    ] {
        tells(step, status, cx);
        assert!(!asks_to_quit(&stand, cx), "{step:?}: Usta left at once");
        assert!(is_asked(cx), "{step:?}: nobody asked");
        click(ids::QUESTION_CANCEL, cx);
        let holding = cx.update(|_, cx| Holding::by(&stand.cockpit, cx));
        assert_eq!(holding.agents, 1, "{step:?}: an update waits for it");
        assert!(at_a_log_out(cx).is_some(), "{step:?}: the Mac waits too");
    }
    tells(QueueStep::Done, AgentStatus::ReadyForReview, cx);
    assert!(at_a_log_out(cx).is_none(), "what is done holds nobody");
    task_waits_for_the_person(&stand, &shop, cx);
    asks_to_quit(&stand, cx);
    assert!(!is_asked(cx));
}

#[gpui_kit::test]
fn the_window_rests_when_copies_of_a_card_leave_from_under_the_standing_pointer(
    cx: &mut TestAppContext,
) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let shop = project("shop");
    let mut at_work = session(&shop, "Watch the tide", AgentStatus::Idle);
    let stands_there = vec![
        BusEvent::Project(Arc::new(shop)),
        BusEvent::Session(Arc::new(at_work.clone())),
    ];
    feed(&stand.shell, cx, stands_there);
    live_for(LONG_AFTER, cx);
    let stood = bounds(cx, ids::home_card(at_work.id)).expect("the card stands on Home");
    cx.simulate_mouse_move(stood.center(), None, Modifiers::default());
    live_for(LONG_AFTER, cx);
    let turns = [
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::NeedsYou,
    ];
    for status in turns {
        at_work.agent_status = status;
        at_work.touch();
        let told = vec![BusEvent::Session(Arc::new(at_work.clone()))];
        feed(&stand.shell, cx, told);
    }
    live_for(LONG_AFTER, cx);
    assert_eq!(nudge(cx), 0, "the window still asks for frames");
}

fn task_waits_for_the_person(stand: &Stand, shop: &Project, cx: &mut VisualTestContext) {
    let resting = session(shop, "Mend the nets", AgentStatus::Idle);
    let mut task = QueuedTask::new(QueueDraft::new(shop.id, "Mend the nets"), 1, time::now());
    task.session_id = Some(resting.id);
    task.step = QueueStep::Asked;
    task.reason = Some(QueueReason::Person);
    assert!(task.was_interrupted());
    let told = vec![
        BusEvent::Session(Arc::new(resting)),
        BusEvent::QueueTask(Arc::new(task)),
    ];
    feed(&stand.shell, cx, told);
    let holding = cx.update(|_, cx| Holding::by(&stand.cockpit, cx));
    assert_eq!(holding.agents, 0, "its agent was stopped by the person");
}

#[gpui_kit::test]
fn a_task_whose_copy_is_being_made_is_not_stopped_without_a_word(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let shop = project("shop");
    let task = QueuedTask::new(QueueDraft::new(shop.id, "Watch the tide"), 0, time::now());
    let begun = task.meets(QueueNews::Begins(SessionId::new()), time::now());
    let begun = begun.unwrap().task;
    assert_eq!(begun.step, QueueStep::Preparing);
    let told = vec![
        BusEvent::Project(Arc::new(shop)),
        BusEvent::QueueTask(Arc::new(begun)),
    ];
    feed(&stand.shell, cx, told);
    assert!(!asks_to_quit(&stand, cx), "Usta left at once");
    assert!(is_asked(cx), "nobody asked");
}

#[gpui_kit::test]
fn a_schedule_stays_with_the_host_and_an_idle_agent_does_not(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    let shop = project("shop");
    Store::open(&stand.file())
        .unwrap()
        .upsert_project(&shop)
        .unwrap();
    stand.opens(cx);
    let host = Arc::clone(stand.host.as_ref().unwrap());
    let (id, process) = an_agent(&stand, false, cx);
    let draft = RoutineDraft {
        task: QueueDraft::new(shop.id, "Check the dependencies"),
        days: RoutineDays::Every,
        clock: NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
    };
    stand.cockpit.update(cx, |it, cx| {
        it.queue_lives_at(Arc::clone(&host), cx);
        it.tells_the_queue(QueueDo::Routine(RoutineDo::Add(draft)), cx);
    });
    wait_until(cx, "the schedule to stand", |cx| {
        let cockpit = &stand.cockpit;
        cockpit.read_with(cx, |it, _| it.state().queue().has_a_schedule())
    });
    asks_to_quit(&stand, cx);
    assert!(!is_asked(cx), "a schedule is no question at every end");
    assert!(host.are_all_left_working(), "the host stays for it");
    let reads = Store::open(&stand.file()).unwrap();
    wait_until(cx, "the idle agent to be stopped", |_| {
        let known = reads.session(id).unwrap().unwrap();
        !known.is_active() && known.trouble.is_none() && !lives(&process)
    });
}
