use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, Lack, Program, Project, ProjectId, Surface, TaskSession, TraceKind,
};
use ade_services::{Condition, Docker, News, Other, Port, Seen, Service};
use ade_ui::closed::as_in_a_release;
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::pretend::{Pretend, Says};
use crate::support::{cockpit, feed, frame, open, open_session, session, trace, wait_until};

struct Desk {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    project: ProjectId,
    open: TaskSession,
}

fn service(name: &str, condition: Condition) -> Service {
    Service {
        name: name.to_owned(),
        project: Some("harbor".to_owned()),
        copy: None,
        condition,
        ports: Vec::new(),
        print: None,
        is_made: true,
        is_on_demand: false,
    }
}

fn port(published: u16, target: u16, is_open_to_the_network: bool) -> Port {
    Port {
        published,
        target,
        is_open_to_the_network,
    }
}

fn shown(services: Vec<Service>) -> News {
    News::Seen(Arc::new(Seen {
        services,
        ..Seen::default()
    }))
}

fn desk<'a>(
    cx: &'a mut TestAppContext,
    surfaces: &[Surface],
    others: &[(&str, AgentStatus)],
) -> (Desk, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let project = Project::new("harbor", "/work/harbor").with_surfaces(surfaces.iter().copied());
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
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    frame(cx);
    let desk = Desk {
        shell,
        cockpit,
        project: project.id,
        open: running,
    };
    (desk, cx)
}

impl Desk {
    fn pretends(&self, news: News, cx: &mut VisualTestContext) {
        let (project, file) = (self.project, PathBuf::from("/work/harbor/compose.yaml"));
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.pretend_services(project, file, news, cx);
            cockpit.show_services(cx);
        });
        frame(cx);
    }
}

fn is_there(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn label(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> String {
    let id = id.into();
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn a_project_without_a_compose_file_has_no_services(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, &[Surface::IosSim, Surface::Web], &[]);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_services(cx));
    frame(cx);
    assert!(!is_there(ids::SERVICES_LIST, cx));
    let active = |cx: &mut VisualTestContext| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.active_surface())
    };
    assert_eq!(active(cx), Some(Surface::IosSim));
}

#[gpui_kit::test]
fn every_service_says_its_state_and_its_port_and_others_only_their_names(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, &[Surface::IosSim], &[]);
    let news = Seen {
        services: vec![
            service("api", Condition::Failed(3)),
            Service {
                ports: vec![port(5433, 5432, false)],
                ..service("db", Condition::Running)
            },
            Service {
                ports: vec![port(9000, 9000, true)],
                ..service("storage", Condition::Healthy)
            },
        ],
        others: vec![Other {
            name: "cache".to_owned(),
            project: Some("ledger".to_owned()),
            is_up: true,
            ports: vec![port(6379, 6379, false)],
        }],
        unread: None,
    };
    desk.pretends(News::Seen(Arc::new(news)), cx);
    assert_eq!(label(ids::service("api"), cx), "api, failed, exit 3");
    assert_eq!(label(ids::service("db"), cx), "db, running, port 5433");
    let told = "storage, healthy, port 9000, open to your network";
    assert_eq!(label(ids::service("storage"), cx), told);
    assert!(is_there(ids::service_page("storage"), cx));
    assert!(!is_there(ids::service_page("db"), cx), "it is no page");

    assert_eq!(label(ids::SERVICES_OTHERS, cx), "1 other on this Mac");
    let other = ids::other_service("cache of ledger");
    assert!(!is_there(other.clone(), cx));
    cx.update(|window, cx| window.click(ids::SERVICES_OTHERS, cx));
    frame(cx);
    assert!(is_there(other, cx));
    assert!(!is_there(ids::service_page("cache"), cx));
}

#[gpui_kit::test]
fn a_fallen_service_never_chooses_the_view_by_itself(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, &[Surface::IosSim, Surface::Android], &[]);
    let file = PathBuf::from("/work/harbor/compose.yaml");
    let news = shown(vec![service("db", Condition::Failed(1))]);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.pretend_services(desk.project, file, news, cx);
    });
    frame(cx);
    assert!(!is_there(ids::SERVICES_LIST, cx));
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_services(cx));
    frame(cx);
    assert!(is_there(ids::SERVICES_LIST, cx));
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_surface(Surface::Android, cx));
    frame(cx);
    assert!(!is_there(ids::SERVICES_LIST, cx));
}

#[gpui_kit::test]
fn a_message_does_not_take_the_services_away(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, &[Surface::IosSim], &[]);
    desk.pretends(shown(vec![service("db", Condition::Running)]), cx);
    let prompt = trace(&desk.open, TraceKind::Prompt, "Look at the log of db");
    feed(&desk.shell, cx, vec![BusEvent::Trace(Arc::new(prompt))]);
    assert!(is_there(ids::SERVICES_LIST, cx));
}

#[gpui_kit::test]
fn who_works_with_the_services_is_named(cx: &mut TestAppContext) {
    let others = [
        ("Trip export", AgentStatus::Working),
        ("Currency picker", AgentStatus::ReadyForReview),
    ];
    let (desk, cx) = desk(cx, &[Surface::IosSim], &others);
    desk.pretends(shown(vec![service("db", Condition::Running)]), cx);
    assert!(is_there(ids::SERVICES_SHARED, cx));
    let named = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.who_shares_services(desk.project));
    assert_eq!(named, ["Trip export"]);
}

#[gpui_kit::test]
fn the_order_stands_while_the_pointer_is_over_the_list(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, &[Surface::IosSim], &[]);
    let services =
        |first: Condition, second: Condition| vec![service("api", first), service("db", second)];
    let before = shown(services(Condition::Healthy, Condition::Healthy));
    desk.pretends(before, cx);
    let tops = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let top = |name| window.find(ids::service(name)).bounds().top();
            (top("api"), top("db"))
        })
    };
    let (api, db) = tops(cx);
    assert!(api < db);
    let view = desk
        .shell
        .read_with(cx, |shell, cx| shell.panel().read(cx).services().clone());
    let mut fell = services(Condition::Healthy, Condition::Failed(1));
    fell.reverse();
    let fell = shown(fell);
    cx.update(|window, cx| window.hover(ids::service("api"), cx));
    frame(cx);
    view.update(cx, |view, cx| view.hears(fell, cx));
    frame(cx);
    assert_eq!(tops(cx), (api, db), "nothing slides from under the hand");
    cx.update(|window, cx| window.hover(ids::PANEL_TABS, cx));
    frame(cx);
    assert_eq!(tops(cx), (db, api), "what fell stands on top");
}

#[gpui_kit::test]
fn a_docker_that_is_not_there_is_one_line(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx, &[Surface::IosSim], &[]);
    for (lack, opens_its_app) in [
        (Lack::NoProgram, false),
        (Lack::NotRunning, true),
        (Lack::NotRunning, false),
        (Lack::TimedOut, false),
    ] {
        let news = News::Lacks {
            lack,
            opens_its_app,
        };
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.show_surface(Surface::IosSim, cx));
        frame(cx);
        desk.pretends(news, cx);
        assert_eq!(is_there(ids::OPEN_DOCKER, cx), opens_its_app);
        assert!(!is_there(ids::SERVICES_LIST, cx));
    }
}

#[gpui_kit::test]
fn a_release_shows_no_services_yet(cx: &mut TestAppContext) {
    as_in_a_release(|| {
        let (desk, cx) = desk(cx, &[Surface::IosSim], &[]);
        desk.pretends(shown(vec![service("db", Condition::Running)]), cx);
        assert!(!is_there(ids::SERVICES_LIST, cx));
    });
}

#[gpui_kit::test]
fn docker_is_asked_only_while_the_services_are_in_view(cx: &mut TestAppContext) {
    let room = TempDir::new().unwrap();
    let root = room.path().join("harbor");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("compose.yaml"), "services: {}\n").unwrap();
    let root = root.canonicalize().unwrap();
    let pretend = Pretend::within(room.path());
    let line = format!(
        "{{\"id\":\"1f\",\"name\":\"harbor-db-1\",\"state\":\"running\",\"status\":\"Up 1 day\",\
         \"project\":\"harbor\",\"service\":\"db\",\"dir\":\"{}\"}}\n",
        root.display()
    );
    let tool = pretend
        .tool("docker")
        .on(&["ps"], Says::printed(&line))
        .on(&["events"], Says::hangs())
        .on(&["compose"], Says::printed("db\n"))
        .ready();

    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let project = Project::new("harbor", &root).with_surfaces([Surface::IosSim]);
    let running = session(&project, "Uneven splits", AgentStatus::Working);
    let events = vec![
        BusEvent::Project(Arc::new(project.clone())),
        BusEvent::Session(Arc::new(running.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        let finds = move || Some(Docker::at(Program::at(tool.clone())));
        cockpit.use_docker(Arc::new(finds), cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    wait_until(cx, "the compose file to be found", |cx| {
        frame(cx);
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.compose_file_of(project.id).is_some()
        })
    });
    assert!(pretend.calls().is_empty(), "nobody looked at the services");

    cockpit.update(cx, |cockpit, cx| cockpit.show_services(cx));
    wait_until(cx, "the service to be listed", |cx| {
        frame(cx);
        is_there(ids::service("db"), cx)
    });
    assert_eq!(label(ids::service("db"), cx), "db, running");
    let view = shell.read_with(cx, |shell, cx| shell.panel().read(cx).services().clone());
    assert!(view.read_with(cx, |view, _| view.is_watching()));

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    frame(cx);
    assert!(!view.read_with(cx, |view, _| view.is_watching()));
    let asked = pretend.calls().len();
    std::thread::sleep(Duration::from_millis(700));
    frame(cx);
    assert_eq!(pretend.calls().len(), asked);
}
