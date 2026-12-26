use std::sync::Arc;

use ade_core::{AgentKind, AgentStatus, BusEvent, PermissionMode, Project, SessionId, Unsent};
use ade_project::{Config, Run};
use ade_ui::cockpit::{Cockpit, Wait, nothing_was_said};
use ade_ui::new_session::NewSessionForm;
use ade_ui::{Shell, ids, new_session, toasts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext};

use crate::support::kept::{self, kept};
use crate::support::keys::press;
use crate::support::repo::Repo;
use crate::support::settings::{choose, click};
use crate::support::yard::{Desk, desk};
use crate::support::{
    agent_says, agent_screen, cockpit, feed, frame, later, open, session, use_fake_agent,
    wait_until,
};

const TASK: &str = "Count the cart twice";

fn queued(shell: &Entity<Shell>, session: SessionId, cx: &mut VisualTestContext) -> Vec<String> {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).queued(session))
}

fn shown(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<SessionId> {
    cockpit(shell, cx).read_with(cx, |cockpit, _| cockpit.shown_session())
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.has_active_dialog(cx))
}

#[gpui_kit::test]
fn a_new_session_begins_with_its_task(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let view = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
    frame(cx);
    cx.update(|window, cx| window.input(TASK, cx));
    frame(cx);
    press(cx, "shift-enter");
    cx.update(|window, cx| window.input("and show the sum", cx));
    frame(cx);
    assert!(is_open(cx), "⇧Enter makes a new line");
    press(cx, "enter");

    assert!(!is_open(cx), "Enter starts");
    let session = shown(&shell, cx).unwrap();
    assert_eq!(
        queued(&shell, session, cx),
        [format!("{TASK}\nand show the sum")],
        "it goes when Claude Code is ready"
    );
}

#[gpui_kit::test]
fn an_empty_field_starts_an_empty_session(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let view = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
    frame(cx);
    press(cx, "enter");
    let session = shown(&shell, cx).unwrap();
    assert!(queued(&shell, session, cx).is_empty());
}

#[gpui_kit::test]
fn a_task_goes_with_its_session_into_a_new_worktree(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let view = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
    wait_until(cx, "the project to be known as a repository", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::NEW_SESSION_PLACE).is_some())
    });
    cx.update(|window, cx| window.input(TASK, cx));
    cx.update(|window, cx| {
        window.within(ids::NEW_SESSION_PLACE_TABS).click(1usize, cx);
    });
    frame(cx);
    click(ids::NEW_SESSION_START, cx);
    let (session, _) = desk.started(None, cx);
    frame(cx);
    assert_eq!(queued(&shell, session, cx), [TASK]);
}

#[gpui_kit::test]
fn what_was_written_is_still_there_when_the_form_was_left(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let view = desk.cockpit.clone();
    let opens = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
        frame(cx);
    };
    opens(cx);
    cx.update(|window, cx| window.input(TASK, cx));
    frame(cx);
    press(cx, "escape");
    assert!(!is_open(cx));
    opens(cx);
    press(cx, "enter");
    let session = shown(&shell, cx).unwrap();
    assert_eq!(queued(&shell, session, cx), [TASK]);
    opens(cx);
    press(cx, "enter");
    let next = shown(&shell, cx).unwrap();
    assert_ne!(next, session);
    assert!(queued(&shell, next, cx).is_empty(), "a task is given once");
}

const CLAUDE: usize = 1;
const SHELL: usize = 4;
const WORKTREE: usize = 1;

fn opens(desk: &Desk, cx: &mut VisualTestContext) {
    let view = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
    frame(cx);
}

fn picks(tabs: &'static str, at: usize, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.within(tabs).click(at, cx));
    frame(cx);
}

fn writes(words: &str, cx: &mut VisualTestContext) {
    click(ids::NEW_SESSION_TASK, cx);
    cx.update(|window, cx| window.input(words, cx));
    frame(cx);
}

fn knows_its_worktrees(desk: &Desk, cx: &mut VisualTestContext) {
    wait_until(cx, "the project to be known as a repository", |cx| {
        frame(cx);
        let offered = cx.update(|window, _| window.try_find(ids::NEW_SESSION_PLACE).is_some());
        let looks = |cockpit: &Cockpit| cockpit.is_surveying(desk.project);
        offered && !desk.cockpit.read_with(cx, |cockpit, _| looks(cockpit))
    });
}

fn is_kept(desk: &Desk, shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    opens(desk, cx);
    picks(ids::NEW_SESSION_PLACE_TABS, 0, cx);
    choose(ids::NEW_SESSION_AGENTS, CLAUDE, cx);
    click(ids::NEW_SESSION_START, cx);
    let session = shown(shell, cx).unwrap();
    assert_eq!(queued(shell, session, cx), [TASK]);
}

#[gpui_kit::test]
fn a_task_that_did_not_go_with_a_shell_is_kept(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    opens(&desk, cx);
    knows_its_worktrees(&desk, cx);
    writes(TASK, cx);
    click(ids::NEW_SESSION_CHOICES, cx);
    choose(ids::NEW_SESSION_AGENTS, SHELL, cx);
    cx.update(|window, _| assert!(window.try_find(ids::NEW_SESSION_TASK).is_none()));
    click(ids::NEW_SESSION_START, cx);
    let first = shown(&shell, cx).unwrap();
    assert!(
        queued(&shell, first, cx).is_empty(),
        "nothing is typed there"
    );

    opens(&desk, cx);
    picks(ids::NEW_SESSION_PLACE_TABS, WORKTREE, cx);
    choose(ids::NEW_SESSION_AGENTS, SHELL, cx);
    click(ids::NEW_SESSION_START, cx);
    desk.started(Some(first), cx);
    frame(cx);
    assert!(!is_open(cx));
    is_kept(&desk, &shell, cx);
}

#[gpui_kit::test]
fn a_form_that_prepares_a_worktree_cannot_be_changed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let other = Repo::new();
    let other = desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("atlas", &other.root), cx)
    });
    let form = cx.update(|window, cx| {
        let cockpit = desk.cockpit.clone();
        let form = cx.new(|cx| NewSessionForm::new(cockpit, Some(desk.project), window, cx));
        new_session::show(form.clone(), window, cx);
        form
    });
    frame(cx);
    knows_its_worktrees(&desk, cx);
    writes(TASK, cx);
    picks(ids::NEW_SESSION_PLACE_TABS, WORKTREE, cx);
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_branch("not a branch", window, cx);
            form.start(window, cx);
            form.set_project(other, cx);
            let before = form.choices();
            form.choose(|choices| choices.agent = AgentKind::Shell, cx);
            assert_eq!(form.project(), Some(desk.project));
            assert_eq!(form.choices(), before);
        });
    });
    writes(" and more", cx);
    wait_until(cx, "the refusal to be explained", |cx| {
        desk.problem(cx).is_some()
    });
    frame(cx);
    assert!(is_open(cx), "the reason stands in the form");
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_branch("usta/first", window, cx);
            form.start(window, cx);
        });
    });
    let (session, _) = desk.started(None, cx);
    frame(cx);
    assert_eq!(queued(&shell, session, cx), [TASK]);
}

#[gpui_kit::test]
fn a_task_stays_when_its_project_left_before_the_worktree_was_there(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    opens(&desk, cx);
    knows_its_worktrees(&desk, cx);
    writes(TASK, cx);
    picks(ids::NEW_SESSION_PLACE_TABS, WORKTREE, cx);
    cx.update(|window, cx| {
        window.click(ids::NEW_SESSION_START, cx);
        desk.cockpit.update(cx, |cockpit, cx| {
            assert!(cockpit.preparing_slot());
            cockpit.remove_project(desk.project, cx);
        });
    });
    wait_until(cx, "the form to close", |cx| {
        frame(cx);
        !is_open(cx)
    });
    let sessions = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.state().sessions().len());
    assert_eq!(sessions, 0);

    let project = desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor", &desk.repo.root), cx)
    });
    let desk = Desk { project, ..desk };
    opens(&desk, cx);
    click(ids::NEW_SESSION_START, cx);
    let session = shown(&shell, cx).unwrap();
    assert_eq!(queued(&shell, session, cx), [TASK]);
}

fn sets_up_with(line: &str, desk: &Desk, cx: &mut VisualTestContext) {
    let run = Run {
        setup: Some(line.to_owned()),
        ..Run::default()
    };
    let config = Config {
        run: run.clone(),
        ..Config::default()
    };
    config.save(&desk.repo.root).unwrap();
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.refresh_setup(desk.project, cx);
        cockpit.approve_run(desk.project, run, cx);
    });
}

#[gpui_kit::test]
fn the_first_task_waits_until_the_setup_is_done(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    sets_up_with("while [ ! -e go ]; do /bin/sleep 0.05; done", &desk, cx);
    opens(&desk, cx);
    knows_its_worktrees(&desk, cx);
    writes(TASK, cx);
    picks(ids::NEW_SESSION_PLACE_TABS, WORKTREE, cx);
    click(ids::NEW_SESSION_SETUP, cx);
    click(ids::NEW_SESSION_START, cx);
    let (session, slot) = desk.started(None, cx);
    agent_says(&shell, cx, session, PermissionMode::Auto);
    let waits = |cx: &mut VisualTestContext| {
        desk.cockpit
            .read_with(cx, |cockpit, cx| cockpit.waits_for(session, cx))
    };
    later(cx);
    frame(cx);
    assert_eq!(waits(cx), Some(Wait::Setup));
    assert_eq!(queued(&shell, session, cx), [TASK]);

    std::fs::write(slot.join("go"), "").unwrap();
    wait_until(cx, "the setup to be over", |cx| {
        waits(cx) != Some(Wait::Setup)
    });
    wait_until(cx, "the task to go", |cx| {
        later(cx);
        queued(&shell, session, cx).is_empty()
    });
}

#[gpui_kit::test]
fn a_new_session_is_called_by_its_task_until_the_agent_names_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    opens(&desk, cx);
    writes(
        "\n  Count the cart twice, once with the coupon and once without it, and compare both sums",
        cx,
    );
    click(ids::NEW_SESSION_START, cx);
    let session = shown(&shell, cx).unwrap();
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(session).unwrap();
        assert_eq!(
            session.title,
            "Count the cart twice, once with the coupon and once without it, and com…"
        );
        assert!(nothing_was_said(session), "the task still waits");
    });
}

#[gpui_kit::test]
fn a_test_never_starts_the_agent_of_this_mac(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    opens(&desk, cx);
    writes(TASK, cx);
    click(ids::NEW_SESSION_START, cx);
    let session = shown(&shell, cx).unwrap();
    wait_until(cx, "the agent that is none", |cx| {
        agent_screen(&shell, session, cx).trim() == "ready"
    });
}

#[gpui_kit::test]
fn a_setup_that_failed_is_told_and_the_task_still_goes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    sets_up_with("exit 3", &desk, cx);
    opens(&desk, cx);
    knows_its_worktrees(&desk, cx);
    writes(TASK, cx);
    picks(ids::NEW_SESSION_PLACE_TABS, WORKTREE, cx);
    click(ids::NEW_SESSION_SETUP, cx);
    click(ids::NEW_SESSION_START, cx);
    let (session, _) = desk.started(None, cx);
    agent_says(&shell, cx, session, PermissionMode::Auto);
    wait_until(cx, "the task to go", |cx| {
        later(cx);
        queued(&shell, session, cx).is_empty()
    });
    let told = cx.update(|_, cx| toasts::shown(cx));
    let why = "The agent begins without it. The Setup tab of the terminal says why.";
    assert!(told.iter().any(|toast| toast.message().as_ref() == why));
}

#[gpui_kit::test]
fn a_session_whose_task_still_waits_is_known_after_a_restart(cx: &mut TestAppContext) {
    let kept = kept(0);
    let mut waits = session(&kept.project, "New session", AgentStatus::Done);
    waits.prompt.clear();
    waits.waits_with(TASK);
    waits.titled_by_its_task = false;
    let words = Unsent {
        queued: vec![TASK.to_owned()],
        ..Unsent::default()
    };
    kept.store.upsert_session(&waits).unwrap();
    kept.store.keep_unsent(waits.id, &words).unwrap();
    let (shell, cx) = kept::open(cx, &kept, &[&waits]);
    let cockpit = cockpit(&shell, cx);
    let never_began = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            nothing_was_said(cockpit.state().session(waits.id).unwrap())
        })
    };
    wait_until(cx, "the words to be read", |cx| never_began(cx));
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(waits.clone()))]);
    assert!(never_began(cx), "the engine does not know about it");
}
