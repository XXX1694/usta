use std::sync::Arc;

use ade_core::{
    AgentKind, AgentStatus, BusEvent, BusRecv, EventBus, PermissionMode, Project, ProjectId,
};
use ade_ui::cockpit::{CenterView, Cockpit, PanelTab};
use ade_ui::new_session::NewSessionForm;
use ade_ui::{ids, new_session, projects};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext, Window};

use crate::support::settings::click;
use crate::support::{
    cockpit, feed, frame, open, open_on, project, session, use_fake_agent, use_plain_shell,
    wait_until,
};

fn names(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> Vec<String> {
    cockpit.read_with(cx, |cockpit, _| {
        cockpit
            .state()
            .projects()
            .iter()
            .map(|project| project.name.clone())
            .collect()
    })
}

fn register(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext, name: &str) -> ProjectId {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new(name, format!("/work/{name}")), cx)
    })
}

#[gpui_kit::test]
fn projects_are_registered_once_reordered_and_removed_with_their_sessions(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let mut published = bus.subscribe();
    let (shell, cx) = open_on(cx, &bus);
    let cockpit = cockpit(&shell, cx);

    let harbor = register(&cockpit, cx, "harbor_app");
    let ledger = register(&cockpit, cx, "ledger_api");
    let atlas = register(&cockpit, cx, "atlas_web");
    assert_eq!(register(&cockpit, cx, "harbor_app"), harbor);
    frame(cx);
    assert_eq!(
        names(&cockpit, cx),
        ["harbor_app", "ledger_api", "atlas_web"]
    );
    let is_seen = |menu: ProjectId, window: &Window| {
        let menu = window.try_find(ids::project_menu(menu));
        menu.is_some_and(|menu| menu.visible())
    };
    crate::support::kept::projects(cx);
    cx.update(|window, cx| {
        assert!(window.find(ids::SIDEBAR_ADD_PROJECT).visible());
        assert!(!is_seen(harbor, window));
        window.hover(ids::sidebar_project(harbor), cx);
    });
    frame(cx);
    cx.update(|window, _| {
        assert!(is_seen(harbor, window));
        assert!(!is_seen(ledger, window));
    });

    cockpit.update(cx, |cockpit, cx| cockpit.move_project(atlas, 0, cx));
    frame(cx);
    assert_eq!(
        names(&cockpit, cx),
        ["atlas_web", "harbor_app", "ledger_api"]
    );
    cockpit.update(cx, |cockpit, cx| cockpit.move_project(atlas, 2, cx));
    frame(cx);
    assert_eq!(
        names(&cockpit, cx),
        ["harbor_app", "ledger_api", "atlas_web"]
    );

    let kept = cockpit.read_with(cx, |cockpit, _| {
        Project::clone(cockpit.state().project(ledger).unwrap())
    });
    let doomed = cockpit.read_with(cx, |cockpit, _| {
        Project::clone(cockpit.state().project(harbor).unwrap())
    });
    let staying = session(&kept, "Rate limits", AgentStatus::Working);
    let leaving = session(&doomed, "Biometric unlock", AgentStatus::Working);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Session(Arc::new(staying.clone())),
            BusEvent::Session(Arc::new(leaving.clone())),
        ],
    );
    cockpit.update(cx, |cockpit, cx| cockpit.open_session(leaving.id, cx));
    frame(cx);

    cockpit.update(cx, |cockpit, cx| cockpit.remove_project(harbor, cx));
    frame(cx);
    assert_eq!(names(&cockpit, cx), ["ledger_api", "atlas_web"]);
    cockpit.read_with(cx, |cockpit, _| {
        assert!(cockpit.state().session(leaving.id).is_none());
        assert!(cockpit.state().session(staying.id).is_some());
        assert_eq!(cockpit.view(), CenterView::Home);
        assert_eq!(cockpit.selected(), None);
    });

    let mut removed = Vec::new();
    let mut stored = 0;
    while let Some(BusRecv::Event(event)) = published.try_recv() {
        match event {
            BusEvent::ProjectRemoved(id) => removed.push(id),
            BusEvent::Project(_) => stored += 1,
            _ => {}
        }
    }
    assert_eq!(removed, [harbor]);
    assert!(
        stored >= 3,
        "every project and every move reaches the store"
    );
}

#[gpui_kit::test]
fn adding_a_folder_detects_its_stack_and_a_missing_folder_is_reported(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        folder.path().join("Cargo.toml"),
        "[package]\nname = \"quay\"\n",
    )
    .unwrap();
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::HOME_WELCOME).visible()));

    let root = folder.path().to_path_buf();
    let added = cx.update(|window, cx| projects::add(&cockpit, root, window, cx));
    cx.run_until_parked();
    drop(added);
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        let projects = cockpit.state().projects();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].stack.as_deref(), Some("Rust"));
        assert_eq!(projects[0].root, folder.path().canonicalize().unwrap());
    });

    for again in [folder.path().to_path_buf(), folder.path().join("")] {
        let added = cx.update(|window, cx| projects::add(&cockpit, again, window, cx));
        cx.run_until_parked();
        drop(added);
        assert_eq!(names(&cockpit, cx).len(), 1);
    }

    let missing = folder.path().join("nowhere");
    let added = cx.update(|window, cx| projects::add(&cockpit, missing, window, cx));
    cx.run_until_parked();
    drop(added);
    frame(cx);
    assert_eq!(names(&cockpit, cx).len(), 1);
    cx.update(|_, cx| assert_eq!(ade_ui::toasts::shown(cx).len(), 1));
}

#[gpui_kit::test]
fn the_new_session_dialog_starts_the_chosen_agent_in_the_project(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);

    cx.update(|window, cx| new_session::open(&cockpit, None, window, cx));
    frame(cx);
    cx.update(|window, _| {
        assert!(window.find(ids::NEW_SESSION_FORM).visible());
        assert_eq!(window.find(ids::NEW_SESSION_START).disabled(), Some(true));
    });
    cx.update(|window, cx| window.click(ids::NEW_SESSION_CANCEL, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::NEW_SESSION_FORM).is_none()));

    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor_app", folder.path()), cx)
    });
    frame(cx);
    cx.update(|window, cx| window.click(ids::STRIP_NEW_SESSION, cx));
    frame(cx);
    cx.update(|window, _| {
        assert!(window.find(ids::NEW_SESSION_FORM).visible());
        assert_ne!(window.find(ids::NEW_SESSION_START).disabled(), Some(true));
    });
    cx.update(|window, cx| window.click(ids::NEW_SESSION_CANCEL, cx));
    frame(cx);
    let form = cx.update(|window, cx| {
        let cockpit = cockpit.clone();
        cx.new(|cx| NewSessionForm::new(cockpit, None, window, cx))
    });
    form.read_with(cx, |form, _| {
        assert_eq!(form.project(), Some(project));
        assert_eq!(form.choices().agent, AgentKind::Claude);
        assert_eq!(form.choices().mode, PermissionMode::Auto);
    });
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.choose(
                |choices| {
                    choices.agent = AgentKind::Shell;
                    choices.mode = PermissionMode::Plan;
                },
                cx,
            );
            form.start(window, cx);
        });
    });
    frame(cx);
    cockpit.read_with(cx, |cockpit, cx| {
        let session = cockpit.selected_session().expect("the new session is open");
        assert_eq!(session.project_id, Some(project));
        assert_eq!(session.agent, AgentKind::Shell);
        assert_eq!(session.permission_mode, PermissionMode::Default);
        assert_eq!(session.project_root, folder.path());
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.panel_tab(), PanelTab::Terminal);
        assert_eq!(cockpit.terminals().read(cx).tabs(session.id).len(), 1);
    });
    cx.update(|window, _| assert!(window.find(ids::SESSION_OPEN_TERMINAL).visible()));
    cx.update(|window, cx| window.click(ids::SESSION_OPEN_TERMINAL, cx));
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| assert!(cockpit.terminal_maximized()));
}

#[gpui_kit::test]
fn an_ended_session_is_read_from_home_and_resumed_only_by_its_button(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let harbor = Project::new("harbor", folder.path());
    let empty = project("empty");
    let mut ended = session(&harbor, "Biometric unlock", AgentStatus::Done);
    ended.agent_session = Some("6020c294-1a2b-4c3d-8e9f-001122334455".to_owned());
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor.clone())),
            BusEvent::Project(Arc::new(empty.clone())),
            BusEvent::Session(Arc::new(ended.clone())),
        ],
    );
    let running = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, cx| {
            cockpit
                .terminals()
                .read(cx)
                .running_agent(ended.id, cx)
                .is_some()
        })
    };

    click(ids::home_project(empty.id), cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Home);
    });
    click(ids::home_project(harbor.id), cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.selected(), Some(ended.id));
    });
    assert!(!running(cx));
    cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.selected_session().unwrap();
        assert_eq!(session.agent_status, AgentStatus::Done);
    });

    cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    frame(cx);
    click(ids::home_resume(ended.id), cx);
    wait_until(cx, "the conversation to be picked up", running);
}

fn open_dialog(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| ade_ui::new_session::open(cockpit, None, window, cx));
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::NEW_SESSION_FORM).visible()));
}

fn press(keys: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.press(keys, cx));
    frame(cx);
}

fn dialog_shown(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::NEW_SESSION_FORM).is_some())
}

fn sessions(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> usize {
    cockpit.read_with(cx, |cockpit, _| cockpit.state().sessions().len())
}

fn harbor(folder: &std::path::Path, cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor_app", folder), cx)
    });
    frame(cx);
}

#[gpui_kit::test]
fn enter_in_the_new_session_dialog_starts_the_session(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    harbor(folder.path(), &cockpit, cx);

    open_dialog(&cockpit, cx);
    press("enter", cx);

    assert_eq!(sessions(&cockpit, cx), 1);
    assert!(!dialog_shown(cx));
}

#[gpui_kit::test]
fn enter_on_a_focused_cancel_starts_nothing(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    harbor(folder.path(), &cockpit, cx);

    open_dialog(&cockpit, cx);
    while cx.update(|window, _| window.find(ids::NEW_SESSION_CANCEL).focused() == Some(false)) {
        press("tab", cx);
    }
    press("enter", cx);

    assert!(!dialog_shown(cx));
    assert_eq!(sessions(&cockpit, cx), 0);
}

#[gpui_kit::test]
fn enter_without_a_project_keeps_the_dialog_and_escape_closes_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);

    open_dialog(&cockpit, cx);
    while cx.update(|window, _| window.find(ids::NEW_SESSION_CANCEL).focused() == Some(false)) {
        press("tab", cx);
    }
    press("shift-tab", cx);
    press("enter", cx);
    assert!(dialog_shown(cx), "nothing can start without a project");
    press("escape", cx);

    assert!(!dialog_shown(cx));
    assert_eq!(sessions(&cockpit, cx), 0);
}

#[gpui_kit::test]
fn a_model_is_picked_with_the_keys_without_leaving_the_dialog(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    harbor(folder.path(), &cockpit, cx);

    open_dialog(&cockpit, cx);
    cx.update(|window, cx| window.click(ids::NEW_SESSION_CHOICES, cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::NEW_SESSION_MODEL, cx));
    frame(cx);
    press("down", cx);
    press("enter", cx);
    assert!(dialog_shown(cx), "Enter in a list only picks");
    assert_eq!(sessions(&cockpit, cx), 0);
    cx.update(|window, cx| window.click(ids::NEW_SESSION_ORCHESTRATOR, cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::NEW_SESSION_START, cx));
    frame(cx);

    cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.selected_session().expect("the new session is open");
        assert_eq!(session.agent, AgentKind::Claude);
        assert_ne!(session.model.as_deref(), Some("Opus"));
        assert!(session.model.is_some());
        assert!(!session.orchestrates);
    });
}
