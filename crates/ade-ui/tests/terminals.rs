#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{
    AgentKind, AgentStatus, BusEvent, BusRecv, GateStatus, Project, SessionId, TaskSession,
};
use ade_ui::cockpit::{CenterView, Choices, Cockpit, PanelTab};
use ade_ui::terminals::Preset;
use ade_ui::{ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::{cockpit, feed, frame, open, use_plain_shell, wait_until};

fn start_shell(
    cockpit: &Entity<Cockpit>,
    folder: &std::path::Path,
    cx: &mut VisualTestContext,
) -> SessionId {
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor_app", folder), cx);
            cockpit.start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
        })
    });
    session.expect("the project exists, so the session starts")
}

fn screen(cockpit: &Entity<Cockpit>, session: SessionId, cx: &mut VisualTestContext) -> String {
    cockpit.read_with(cx, |cockpit, cx| {
        cockpit
            .terminals()
            .read(cx)
            .active(session)
            .and_then(|tab| tab.view.read(cx).screen_text())
            .unwrap_or_default()
    })
}

fn known(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &mut VisualTestContext,
) -> Arc<TaskSession> {
    cockpit.read_with(cx, |cockpit, _| {
        Arc::clone(cockpit.state().session(session).unwrap())
    })
}

fn status(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &mut VisualTestContext,
) -> (AgentStatus, String) {
    cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit
            .state()
            .session(session)
            .expect("the session is known");
        (
            session.agent_status,
            session.activity.clone().unwrap_or_default(),
        )
    })
}

#[gpui_kit::test]
fn a_new_session_runs_its_program_in_the_terminal_tab(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    let session = start_shell(&cockpit, folder.path(), cx);

    cockpit.read_with(cx, |cockpit, cx| {
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.selected(), Some(session));
        assert_eq!(cockpit.panel_tab(), PanelTab::Terminal);
        assert!(!cockpit.panel_collapsed());
        let terminals = cockpit.terminals().read(cx);
        let tabs = terminals.tabs(session);
        assert_eq!(tabs.len(), 1);
        assert!(tabs[0].agent);
        assert_eq!(tabs[0].name, "Shell");
    });

    wait_until(cx, "the shell to start", |cx| {
        cockpit.read_with(cx, |cockpit, cx| {
            let terminals = cockpit.terminals().read(cx);
            terminals
                .active(session)
                .is_some_and(|tab| tab.view.read(cx).grid().is_some())
        })
    });
    cx.update(|window, _| assert!(window.find(ids::TERMINAL_TABS).visible()));

    cx.update(|window, cx| {
        window.input("echo usta-$((6*7)) && pwd", cx);
        window.press("enter", cx);
    });
    let folder_name = folder
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    wait_until(cx, "the typed command to print", |cx| {
        let text = screen(&cockpit, session, cx);
        text.contains("usta-42") && text.contains(&folder_name)
    });
    assert_eq!(status(&cockpit, session, cx).0, AgentStatus::Idle);

    cx.update(|window, cx| {
        window.input("exit 3", cx);
        window.press("enter", cx);
    });
    wait_until(cx, "the session to notice the exit", |cx| {
        status(&cockpit, session, cx).0 == AgentStatus::Failed
    });
    assert_eq!(
        status(&cockpit, session, cx).1,
        "The agent exited with code 3"
    );
    cx.update(|window, _| assert!(window.find(ids::TERMINAL_ENDED).visible()));

    cx.update(|window, cx| window.click(ids::TERMINAL_RESTART, cx));
    wait_until(cx, "the program to start again", |cx| {
        status(&cockpit, session, cx).0 == AgentStatus::Idle
    });
    cx.update(|window, _| assert!(window.try_find(ids::TERMINAL_ENDED).is_none()));
}

#[gpui_kit::test]
fn a_session_keeps_extra_tabs_and_drops_them_with_its_project(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    let session = start_shell(&cockpit, folder.path(), cx);
    let terminals = cockpit.read_with(cx, |cockpit, _| cockpit.terminals().clone());

    let known = known(&cockpit, session, cx);
    let (second, third) = cx.update(|window, cx| {
        terminals.update(cx, |terminals, cx| {
            let second = terminals.open_preset(&known, Preset::Shell, window, cx);
            let third = terminals.open_preset(&known, Preset::Shell, window, cx);
            (second, third)
        })
    });
    frame(cx);
    terminals.read_with(cx, |terminals, _| {
        let names: Vec<&str> = terminals
            .tabs(session)
            .iter()
            .map(|tab| tab.name.as_str())
            .collect();
        assert_eq!(names, ["Shell", "Shell 2", "Shell 3"]);
        assert_eq!(terminals.active(session).map(|tab| tab.id), Some(third));
        assert!(!terminals.tab(session, second).unwrap().agent);
    });
    cx.update(|window, _| {
        assert!(window.find(ids::terminal_tab(second.value())).visible());
        assert!(window.find(ids::terminal_close(second.value())).visible());
    });

    cx.update(|window, cx| window.click(ids::terminal_tab(second.value()), cx));
    frame(cx);
    terminals.read_with(cx, |terminals, _| {
        assert_eq!(terminals.active(session).map(|tab| tab.id), Some(second));
    });

    cx.update(|window, cx| window.click(ids::terminal_close(second.value()), cx));
    frame(cx);
    terminals.read_with(cx, |terminals, _| {
        assert_eq!(terminals.tabs(session).len(), 2);
        assert!(terminals.tab(session, second).is_none());
        assert!(terminals.active(session).is_some());
    });

    cx.update(|window, cx| window.click(ids::TERMINAL_MAXIMIZE, cx));
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| assert!(cockpit.terminal_maximized()));
    cx.update(|window, _| {
        assert!(window.try_find(ids::COMPOSER).is_none());
        assert!(window.find(ids::TERMINAL_TABS).visible());
    });
    cx.update(|window, cx| window.click(ids::TERMINAL_MAXIMIZE, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::COMPOSER).visible()));

    let project = cockpit.read_with(cx, |cockpit, _| cockpit.state().projects()[0].id);
    cockpit.update(cx, |cockpit, cx| cockpit.remove_project(project, cx));
    frame(cx);
    terminals.read_with(cx, |terminals, _| {
        assert!(terminals.tabs(session).is_empty())
    });
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Home);
        assert!(cockpit.state().session(session).is_none());
        assert!(cockpit.state().projects().is_empty());
    });
}

#[gpui_kit::test]
fn the_terminal_shortcut_hides_and_shows_the_session_terminal(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    start_shell(&cockpit, folder.path(), cx);
    frame(cx);

    let toggle = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.toggle_terminal(window, cx));
        });
        frame(cx);
    };
    toggle(cx);
    cockpit.read_with(cx, |cockpit, _| assert!(cockpit.panel_collapsed()));
    cx.update(|window, _| assert!(window.try_find(ids::TERMINAL_TABS).is_none()));

    toggle(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert!(!cockpit.panel_collapsed());
        assert_eq!(cockpit.panel_tab(), PanelTab::Terminal);
    });

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    toggle(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert!(!cockpit.panel_collapsed());
        assert_eq!(cockpit.panel_tab(), PanelTab::Terminal);
    });
}

#[gpui_kit::test]
fn an_ended_session_stays_while_one_of_its_terminals_is_running(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    let first = start_shell(&cockpit, folder.path(), cx);
    let terminals = cockpit.read_with(cx, |cockpit, _| cockpit.terminals().clone());
    let agent_tab = terminals.read_with(cx, |terminals, _| terminals.tabs(first)[0].id);
    wait_until(cx, "the shell to start", |cx| {
        status(&cockpit, first, cx).0 == AgentStatus::Idle
    });
    cx.update(|window, cx| {
        window.input("exit", cx);
        window.press("enter", cx);
    });
    wait_until(cx, "the session to end", |cx| {
        status(&cockpit, first, cx).0 == AgentStatus::Done
    });
    let ended = known(&cockpit, first, cx);
    let extra = cx.update(|window, cx| {
        terminals.update(cx, |terminals, cx| {
            terminals.open_preset(&ended, Preset::Shell, window, cx)
        })
    });
    wait_until(cx, "the extra shell to start", |cx| {
        terminals.read_with(cx, |terminals, cx| terminals.running_in(first, cx) == 1)
    });
    start_shell(&cockpit, folder.path(), cx);

    let project = cockpit.read_with(cx, |cockpit, _| cockpit.state().projects()[0].id);
    let end_another = |cx: &mut VisualTestContext| {
        let mut ended = TaskSession::new("Finished earlier", "", folder.path());
        ended.project_id = Some(project);
        ended.agent_status = AgentStatus::Done;
        cockpit.update(cx, |cockpit, cx| {
            cockpit.receive(vec![BusRecv::Event(BusEvent::Session(Arc::new(ended)))], cx);
        });
    };
    for _ in 0..12 {
        end_another(cx);
    }
    cockpit.read_with(cx, |cockpit, cx| {
        assert!(cockpit.state().session(first).is_some());
        let terminals = cockpit.terminals().read(cx);
        assert_eq!(terminals.tabs(first).len(), 2);
        assert_eq!(terminals.running_in(first, cx), 1);
        assert!(terminals.busy_sessions(cx).contains(&first));
    });

    terminals.update(cx, |terminals, cx| {
        terminals.close(first, extra, cx);
        terminals.close(first, agent_tab, cx);
    });
    end_another(cx);
    cockpit.read_with(cx, |cockpit, cx| {
        assert!(cockpit.state().session(first).is_none());
        assert!(cockpit.terminals().read(cx).tabs(first).is_empty());
    });
}

#[gpui_kit::test]
fn hiding_the_terminal_by_key_gives_the_keyboard_to_the_message_box(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    start_shell(&cockpit, folder.path(), cx);
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    frame(cx);

    for (keys, word) in [("ctrl-`", "one "), ("cmd-j", "two ")] {
        cx.update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
        });
        frame(cx);
        cx.simulate_keystrokes(keys);
        frame(cx);
        cockpit.read_with(cx, |cockpit, _| assert!(cockpit.panel_collapsed()));
        cx.update(|window, cx| window.input(word, cx));
        frame(cx);
    }
    let written = shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).value()
    });
    assert_eq!(written, "one two ");
}

#[gpui_kit::test]
fn a_new_tab_takes_the_first_free_number(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    let session = start_shell(&cockpit, folder.path(), cx);
    let open_tab = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.new_terminal(window, cx));
        });
    };
    open_tab(cx);
    open_tab(cx);
    let terminals = cockpit.read_with(cx, |cockpit, _| cockpit.terminals().clone());
    terminals.update(cx, |terminals, cx| {
        let second = terminals.tabs(session)[1].id;
        terminals.close(session, second, cx);
    });
    open_tab(cx);
    open_tab(cx);
    terminals.read_with(cx, |terminals, _| {
        let names: Vec<&str> = terminals
            .tabs(session)
            .iter()
            .map(|tab| tab.name.as_str())
            .collect();
        assert_eq!(names, ["Shell", "Shell 3", "Shell 2", "Shell 4"]);
    });
}

#[gpui_kit::test]
fn a_session_that_ends_during_its_checks_shows_none_running(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    let id = start_shell(&cockpit, folder.path(), cx);
    wait_until(cx, "the shell to start", |cx| {
        cockpit.read_with(cx, |cockpit, cx| {
            cockpit.terminals().read(cx).running_agent(id, cx).is_some()
        })
    });
    let known = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        })
    };
    let mut checking = known(cx).with_gate_status(GateStatus::Running);
    checking.touch();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(checking))]);

    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
        window.input("exit", cx);
        window.press("enter", cx);
    });
    wait_until(cx, "the session to end", |cx| {
        known(cx).agent_status == AgentStatus::Done
    });

    assert_eq!(known(cx).gate_status, GateStatus::NotRun);
}
