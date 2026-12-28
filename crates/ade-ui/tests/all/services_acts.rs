use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Program, Project, ProjectId, Surface};
use ade_services::{Act, Docker, Lsof};
use ade_ui::ServicesView;
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, ElementId, Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::pretend::{Pretend, Says};
use crate::support::agent::write;
use crate::support::{
    cockpit, feed, frame, open, open_session, session, use_plain_shell, wait_until,
};

const WHOLE: &str = r#"{"services":{"db":{"ports":[{"host_ip":"127.0.0.1","target":5432,"published":"5433"}]},"worker":{"volumes":[{"type":"bind","source":"/var/run/docker.sock","target":"/s"}]}}}"#;

struct Yard {
    cockpit: Entity<Cockpit>,
    view: Entity<ServicesView>,
    pretend: Pretend,
    root: PathBuf,
    project: ProjectId,
    _room: TempDir,
}

fn line(root: &std::path::Path, service: &str, state: &str, project: &str, port: u16) -> String {
    format!(
        "{{\"id\":\"1f\",\"name\":\"{project}-{service}-1\",\"state\":\"{state}\",\
         \"status\":\"Exited (0) now\",\"ports\":\"127.0.0.1:{port}->5432/tcp\",\
         \"project\":\"{project}\",\"service\":\"{service}\",\"dir\":\"{}\",\"print\":\"1\"}}\n",
        root.display()
    )
}

impl Yard {
    fn docker(&self, listed: &str, whole: &str) -> PathBuf {
        self.pretend
            .tool("docker")
            .on(&["ps"], Says::printed(listed))
            .on(&["events"], Says::hangs())
            .on(&["compose", "config"], Says::printed("db\nworker\n"))
            .on(
                &["compose", "--profile", "*", "config", "--format"],
                Says::printed(whole),
            )
            .on(
                &["compose", "--profile", "*", "config", "--hash"],
                Says::printed("db 1\nworker 2\n"),
            )
            .on(&["compose", "--profile"], Says::printed("db\nworker\n"))
            .on(&["compose"], Says::printed("done\n"))
            .ready()
    }

    fn lsof(&self, says: Says) -> PathBuf {
        self.pretend.tool("lsof").on(&[], says).ready()
    }

    fn orders(&self) -> Vec<String> {
        let lines = self.pretend.lines().into_iter();
        let is_an_order = |line: &String| {
            [" up ", " start ", " stop ", " restart "]
                .iter()
                .any(|verb| line.contains(verb))
                || line.ends_with(" stop")
        };
        lines.filter(is_an_order).collect()
    }

    fn acts(&self, act: Act, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            self.view
                .update(cx, |view, cx| view.asks_or_acts(act, window, cx));
        });
        frame(cx);
    }

    fn rests(&self, what: &str, cx: &mut VisualTestContext) {
        wait_until(cx, what, |cx| {
            frame(cx);
            !self.view.read_with(cx, |view, _| view.is_busy())
        });
    }
}

fn yard<'a>(
    cx: &'a mut TestAppContext,
    listed: impl Fn(&std::path::Path) -> String,
    others: &[(&str, AgentStatus)],
) -> (Yard, &'a mut VisualTestContext) {
    let room = TempDir::new().unwrap();
    let root = room.path().join("harbor");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("compose.yaml"), "services: {}\n").unwrap();
    let root = root.canonicalize().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let project = Project::new("harbor", &root).with_surfaces([Surface::IosSim]);
    let running = session(&project, "Uneven splits", AgentStatus::Working);
    let mut events = vec![
        BusEvent::Project(Arc::new(project.clone())),
        BusEvent::Session(Arc::new(running.clone())),
    ];
    for (title, status) in others {
        let other = session(&project, title, *status);
        events.push(BusEvent::Session(Arc::new(other)));
    }
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let cockpit = cockpit(&shell, cx);
    let view = shell.read_with(cx, |shell, cx| shell.panel().read(cx).services().clone());
    let yard = Yard {
        cockpit,
        view,
        pretend: Pretend::within(room.path()),
        root,
        project: project.id,
        _room: room,
    };
    let tool = yard.docker(&listed(&yard.root), WHOLE);
    let lsof = yard.lsof(Says::failed(1, ""));
    let home = yard._room.path().join("home");
    yard.cockpit.update(cx, |cockpit, cx| {
        cockpit.use_home(home, cx);
        let finds = move || Some(Docker::at(Program::at(tool.clone())));
        cockpit.use_docker(Arc::new(finds), cx);
        let finds = move || Some(Lsof::at(Program::at(lsof.clone())));
        cockpit.use_lsof(Arc::new(finds));
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    wait_until(cx, "the compose file to be found", |cx| {
        frame(cx);
        yard.cockpit.read_with(cx, |cockpit, _| {
            cockpit.compose_file_of(yard.project).is_some()
        })
    });
    yard.cockpit
        .update(cx, |cockpit, cx| cockpit.show_services(cx));
    wait_until(cx, "the services to be listed", |cx| {
        frame(cx);
        is_there(ids::service("db"), cx)
    });
    (yard, cx)
}

fn is_there(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn label(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> String {
    let id = id.into();
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn nothing(_: &std::path::Path) -> String {
    String::new()
}

#[gpui_kit::test]
fn the_first_start_asks_and_a_changed_file_asks_again(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    assert!(is_there(ids::SERVICES_ALL, cx));
    cx.update(|window, cx| window.click(ids::service_start("db"), cx));
    yard.rests("the file to be read", cx);
    let asked = label(ids::SERVICES_QUESTION, cx);
    assert_eq!(asked, "Allow Usta to start these services?");
    assert!(yard.orders().is_empty(), "nothing runs before the answer");

    cx.update(|window, cx| window.click(ids::SERVICES_ALLOW, cx));
    wait_until(cx, "db to be started", |cx| {
        frame(cx);
        !yard.orders().is_empty()
    });
    yard.rests("the command to end", cx);
    assert_eq!(yard.orders(), ["docker compose up -d -- db"]);
    assert!(!is_there(ids::SERVICES_QUESTION, cx));

    yard.acts(Act::StartAll, cx);
    yard.rests("the second command", cx);
    assert_eq!(yard.orders()[1..], ["docker compose up -d"]);

    yard.docker("", &WHOLE.replace("5433", "5434"));
    yard.acts(Act::Start("db".to_owned()), cx);
    yard.rests("the changed file to be read", cx);
    let asked = label(ids::SERVICES_QUESTION, cx);
    assert_eq!(asked, "compose.yaml changed since you allowed it");
    assert!(!is_there(ids::SERVICES_ALL, cx), "the question comes first");
    assert_eq!(yard.orders().len(), 2);
}

#[gpui_kit::test]
fn a_taken_port_is_said_under_the_service_and_nothing_starts(cx: &mut TestAppContext) {
    let elsewhere = |_: &std::path::Path| {
        let other = std::path::Path::new("/nowhere/ledger");
        line(other, "store", "running", "ledger", 5433)
    };
    let (yard, cx) = yard(cx, elsewhere, &[]);
    yard.acts(Act::Start("db".to_owned()), cx);
    yard.rests("the file to be read", cx);
    cx.update(|window, cx| window.click(ids::SERVICES_ALLOW, cx));
    wait_until(cx, "the port to be looked at", |cx| {
        frame(cx);
        is_there(ids::SERVICE_TROUBLE, cx)
    });
    let told = label(ids::SERVICE_TROUBLE, cx);
    assert_eq!(told, "Port 5433 is used by store of ledger.");
    assert_eq!(label(ids::service("db"), cx), "db, not started");
    assert!(yard.orders().is_empty());
}

#[gpui_kit::test]
fn a_port_that_a_program_of_the_mac_holds_names_it_and_nothing_starts(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    yard.lsof(Says::printed("p4312\ncOld\\x20Node\nn127.0.0.1:5433\n"));
    yard.acts(Act::Start("db".to_owned()), cx);
    yard.rests("the file to be read", cx);
    cx.update(|window, cx| window.click(ids::SERVICES_ALLOW, cx));
    wait_until(cx, "the port to be looked at", |cx| {
        frame(cx);
        is_there(ids::SERVICE_TROUBLE, cx)
    });
    let told = label(ids::SERVICE_TROUBLE, cx);
    assert_eq!(told, "Port 5433 is used by Old Node, PID 4312.");
    assert!(yard.orders().is_empty());
}

#[gpui_kit::test]
fn a_service_that_another_session_needs_is_not_stopped_at_once(cx: &mut TestAppContext) {
    let running = |root: &std::path::Path| line(root, "db", "running", "harbor", 5433);
    let others = [("Trip export", AgentStatus::Working)];
    let (yard, cx) = yard(cx, running, &others);
    let services = yard.view.read_with(cx, |view, _| view.services());
    let db = services.into_iter().find(|it| it.name == "db").unwrap();
    yard.acts(Act::Stop(db.clone()), cx);
    assert!(yard.orders().is_empty(), "it asks first");
    cx.update(|window, cx| window.press("escape", cx));
    frame(cx);
    assert!(yard.orders().is_empty() && !yard.view.read_with(cx, |view, _| view.is_busy()));

    yard.acts(Act::Stop(db), cx);
    cx.update(|window, cx| window.press("enter", cx));
    frame(cx);
    wait_until(cx, "db to be stopped", |cx| {
        frame(cx);
        !yard.orders().is_empty()
    });
    assert_eq!(yard.orders(), ["docker compose -p harbor stop -- db"]);
    yard.rests("the command to end", cx);
}

#[gpui_kit::test]
fn a_command_that_fails_says_why_under_its_service(cx: &mut TestAppContext) {
    let stopped = |root: &std::path::Path| line(root, "db", "exited", "harbor", 5433);
    let (yard, cx) = yard(cx, stopped, &[]);
    yard.acts(Act::Start("db".to_owned()), cx);
    yard.rests("the file to be read", cx);
    let why = "Error response from daemon: no such image: shop:9";
    let listed = line(&yard.root, "db", "exited", "harbor", 5433);
    yard.pretend
        .tool("docker")
        .on(&["ps"], Says::printed(&listed))
        .on(&["compose", "config"], Says::printed("db\n"))
        .on(
            &["compose", "--profile", "*", "config", "--format"],
            Says::printed(WHOLE),
        )
        .on(&["compose", "--profile"], Says::printed("db 1\n"))
        .on(&["compose", "start"], Says::failed(1, why))
        .ready();
    cx.update(|window, cx| window.click(ids::SERVICES_ALLOW, cx));
    wait_until(cx, "the command to fail", |cx| {
        frame(cx);
        is_there(ids::SERVICE_TROUBLE, cx)
    });
    assert_eq!(label(ids::SERVICE_TROUBLE, cx), why);
    assert!(is_there(ids::SERVICES_TERMINAL, cx));
}

#[gpui_kit::test]
fn the_log_goes_into_the_field_once_without_its_keys(cx: &mut TestAppContext) {
    let stopped = |root: &std::path::Path| line(root, "db", "exited", "harbor", 5433);
    let (yard, cx) = yard(cx, stopped, &[]);
    fs::write(yard.root.join(".env"), "DB_PASSWORD=USTA_LEAK_7f3a9c\n").unwrap();
    let listed = line(&yard.root, "db", "exited", "harbor", 5433);
    yard.pretend
        .tool("docker")
        .on(&["ps"], Says::printed(&listed))
        .on(&["events"], Says::hangs())
        .on(&["compose", "config"], Says::printed("db\n"))
        .on(&["compose", "--profile"], Says::printed("db\n"))
        .on(
            &["compose", "-p", "harbor", "logs"],
            Says::printed("ready\nFATAL: password USTA_LEAK_7f3a9c is wrong\n"),
        )
        .ready();
    cx.update(|window, cx| window.click(ids::service("db"), cx));
    wait_until(cx, "the log to be read", |cx| {
        frame(cx);
        is_there(ids::SERVICE_LOG_GIVE, cx)
    });
    let session = yard.view.read_with(cx, |view, _| view.session().clone());
    write(cx, "Please look", "");
    let message = |cx: &mut VisualTestContext| session.read_with(cx, |view, cx| view.message(cx));
    cx.update(|window, cx| window.click(ids::SERVICE_LOG_GIVE, cx));
    wait_until(cx, "the log to stand in the field", |cx| {
        frame(cx);
        message(cx).contains("log-of-db.txt")
    });
    let told = message(cx);
    assert!(told.starts_with("Please look\n"), "{told}");
    let given = ade_core::enclosed::opened(&told);
    let [file] = given.files.as_slice() else {
        panic!("one file goes along: {told}");
    };
    let written = fs::read_to_string(file).unwrap();
    assert!(written.contains("FATAL: password") && !written.contains("USTA_LEAK"));

    cx.update(|window, cx| window.click(ids::SERVICE_LOG_GIVE, cx));
    frame(cx);
    std::thread::sleep(std::time::Duration::from_millis(300));
    frame(cx);
    assert_eq!(message(cx), told, "twice is once");
}

#[gpui_kit::test]
fn a_project_of_the_same_name_elsewhere_is_named_and_left_alone(cx: &mut TestAppContext) {
    let elsewhere = |root: &std::path::Path| {
        let far = root.parent().unwrap().join("far");
        fs::create_dir_all(&far).unwrap();
        line(&far, "db", "running", "harbor", 5433)
    };
    let (yard, cx) = yard(cx, elsewhere, &[]);
    let named = WHOLE.replacen('{', "{\"name\":\"harbor\",", 1);
    let far = elsewhere(&yard.root);
    yard.docker(&far, &named);
    yard.acts(Act::StopAll, cx);
    yard.rests("the file to be read", cx);
    let told = label(ids::SERVICE_TROUBLE, cx);
    assert!(
        told.starts_with("Docker already has a project harbor, from "),
        "{told}"
    );
    assert!(yard.orders().is_empty());
}

#[gpui_kit::test]
fn a_start_that_restarts_what_another_session_needs_asks(cx: &mut TestAppContext) {
    let changed = |root: &std::path::Path| {
        line(root, "db", "running", "harbor", 5433).replace("\"print\":\"1\"", "\"print\":\"9\"")
    };
    let others = [("Trip export", AgentStatus::Working)];
    let (yard, cx) = yard(cx, changed, &others);
    yard.acts(Act::StartAll, cx);
    yard.rests("the file to be read", cx);
    cx.update(|window, cx| window.click(ids::SERVICES_ALLOW, cx));
    wait_until(cx, "the question", |cx| {
        frame(cx);
        is_there(ids::QUESTION_ANSWER, cx)
    });
    assert!(yard.orders().is_empty(), "it asks first");
    cx.update(|window, cx| window.press("escape", cx));
    frame(cx);
    assert!(yard.orders().is_empty());

    yard.acts(Act::StartAll, cx);
    wait_until(cx, "the question again", |cx| {
        frame(cx);
        is_there(ids::QUESTION_ANSWER, cx)
    });
    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "all to be started", |cx| {
        frame(cx);
        !yard.orders().is_empty()
    });
    assert_eq!(yard.orders(), ["docker compose up -d"]);
    yard.rests("the command to end", cx);
}

#[gpui_kit::test]
fn a_pinned_panel_asks_about_everybody_but_its_own_session(cx: &mut TestAppContext) {
    let others = [("Trip export", AgentStatus::Working)];
    let (yard, cx) = yard(cx, nothing, &others);
    let named = |cx: &mut VisualTestContext| {
        yard.cockpit
            .read_with(cx, |cockpit, _| cockpit.who_shares_services(yard.project))
    };
    assert_eq!(named(cx), ["Trip export"]);
    yard.cockpit.update(cx, |cockpit, cx| {
        let here = cockpit.selected();
        let sessions = cockpit.state().sessions().iter();
        let mut other = sessions.filter(|session| Some(session.id) != here);
        let other = other.next().map(|session| session.id).unwrap();
        cockpit.panel_stands_apart(true, cx);
        cockpit.keep_the_panel_with(here, cx);
        cockpit.open_session(other, cx);
    });
    assert_eq!(
        named(cx),
        ["Trip export"],
        "the panel is still of the first"
    );
}

#[gpui_kit::test]
fn only_the_panel_that_is_seen_asks_docker(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    let watches =
        |cx: &mut VisualTestContext| yard.view.read_with(cx, |view, _| view.is_watching());
    assert!(watches(cx));
    for (is_apart, is_asked) in [(true, false), (false, true)] {
        yard.cockpit
            .update(cx, |cockpit, cx| cockpit.panel_stands_apart(is_apart, cx));
        frame(cx);
        assert_eq!(watches(cx), is_asked);
    }
}

#[gpui_kit::test]
fn the_window_of_the_panel_knows_its_services_at_once(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    yard.cockpit
        .update(cx, |cockpit, cx| cockpit.panel_stands_apart(true, cx));
    frame(cx);
    let chat = yard.view.read_with(cx, |view, _| view.session().clone());
    let new = cx.update(|_, cx| {
        let new = cx.new(|cx| ServicesView::new(yard.cockpit.clone(), chat, cx));
        new.update(cx, |new, cx| new.stands_apart(cx));
        new
    });
    assert!(new.read_with(cx, |new, _| new.is_watching()));
}
