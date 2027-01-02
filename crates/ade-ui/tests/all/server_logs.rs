use std::fs;
use std::sync::Arc;

use ade_core::strangers::Strangers;
use ade_core::{
    AgentStatus, BusEvent, BusQueue, BusRecv, EventBus, Project, ProjectId, Surface, TextSize,
    UserReply,
};
use ade_project::{LogSource, LogSources};
use ade_services::Condition;
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::sources::{Flowing, Place, Sources};
use ade_ui::{ServicesView, ids, text_size};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, ElementId, Entity, TestAppContext, VisualTestContext, px, size};
use tempfile::TempDir;

use crate::support::services::{port, service, shown};
use crate::support::{
    cockpit, feed, frame, open, open_session, session, use_plain_shell, wait_until,
};

const KEY: &str = "USTA_LEAK_7f3a9c";

struct Yard {
    cockpit: Entity<Cockpit>,
    view: Entity<ServicesView>,
    room: TempDir,
    project: ProjectId,
    replies: BusQueue,
}

fn yard<'a>(
    cx: &'a mut TestAppContext,
    command: &str,
    was_on: bool,
) -> (Yard, &'a mut VisualTestContext) {
    let room = TempDir::new().unwrap();
    let root = room.path().join("harbor");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join(".env"), format!("DB_PASSWORD={KEY}\n")).unwrap();
    let project = Project::new("harbor", &root).with_surfaces([Surface::IosSim]);
    let mut source = LogSource::new("harbor-web", command).unwrap();
    source.was_on = was_on;
    let home = room.path().join("home");
    LogSources::at(&home).save(project.id, &[source]).unwrap();
    let bus = EventBus::default();
    let replies = bus.queue(|event| matches!(event, BusEvent::Reply(_)));
    let (shell, cx) = open(cx, Some(bus));
    use_plain_shell(&shell, cx);
    let running = session(&project, "Uneven splits", AgentStatus::Working);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_home(home, cx));
    let events = vec![
        BusEvent::Project(Arc::new(project.clone())),
        BusEvent::Session(Arc::new(running.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let view = shell.read_with(cx, |shell, cx| shell.panel().read(cx).services().clone());
    cockpit.update(cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Preview, cx);
        cockpit.show_services(cx);
    });
    wait_until(cx, "the source to stand in the list", |cx| {
        frame(cx);
        is_there(ids::far_log("harbor-web"), cx)
    });
    let yard = Yard {
        cockpit,
        view,
        room,
        project: project.id,
        replies,
    };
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

fn press(id: impl Into<ElementId>, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

impl Yard {
    fn flowing(&self, cx: &mut VisualTestContext) -> Flowing {
        let place = Place {
            project: self.project,
            name: "harbor-web".to_owned(),
        };
        self.cockpit.read_with(cx, |cockpit, cx| {
            let sources = cockpit.sources().read(cx);
            sources.flowing(&place, cx)
        })
    }

    fn kept(&self) -> Vec<LogSource> {
        let home = self.room.path().join("home");
        LogSources::at(&home).load(self.project).unwrap()
    }
}

#[gpui_kit::test]
fn errors_of_a_server_stand_in_groups_and_one_goes_to_the_agent(cx: &mut TestAppContext) {
    let says = format!(
        "for n in 1 2 3; do echo \"INFO order $n\"; echo \"ERROR payment $n failed {KEY}\"; \
         echo '    at charge (pay.js:9)'; done; sleep 60"
    );
    let (mut yard, cx) = yard(cx, &says, false);
    assert_eq!(yard.flowing(cx), Flowing::Stopped, "it never starts itself");
    press(ids::far_log("harbor-web"), cx);
    press(ids::far_log_act("harbor-web"), cx);
    wait_until(cx, "the errors to come", |cx| {
        frame(cx);
        let page = yard.view.read_with(cx, |view, _| view.page());
        page.is_some_and(|page| page.groups.first().is_some_and(|group| group.count == 3))
    });
    frame(cx);
    assert_eq!(yard.flowing(cx), Flowing::Flows);
    let page = yard.view.read_with(cx, |view, _| view.page()).unwrap();
    assert_eq!(page.groups.len(), 1);
    assert!(yard.kept()[0].was_on);
    assert!(is_there(ids::log_group(&page.groups[0].title), cx));

    press(ids::SERVICE_LOG_GIVE, cx);
    let session = yard.view.read_with(cx, |view, _| view.session().clone());
    let message = |cx: &mut VisualTestContext| session.read_with(cx, |view, cx| view.message(cx));
    wait_until(cx, "the group to stand in the field", |cx| {
        frame(cx);
        message(cx).contains("log-of-harbor-web.txt")
    });
    let told = message(cx);
    assert!(told.contains("came 3 times"), "{told}");
    let marked = std::iter::from_fn(|| yard.replies.try_recv()).find_map(|event| match event {
        BusEvent::Reply(reply) => match &*reply {
            UserReply::HasTextOf { strangers, .. } => Some(strangers.clone()),
            _ => None,
        },
        _ => None,
    });
    assert_eq!(marked, Some(Strangers::place("harbor-web")));
    let given = ade_core::enclosed::opened(&told);
    let written = fs::read_to_string(given.files[0]).unwrap();
    assert!(written.contains("Seen 3 times") && written.contains("at charge"));
    assert!(!written.contains(KEY), "{written}");

    press(ids::far_log_act("harbor-web"), cx);
    assert!(matches!(yard.flowing(cx), Flowing::StoppedAt(_)));
    wait_until(cx, "the stop to be kept", |_| !yard.kept()[0].was_on);
    assert!(label(ids::far_log("harbor-web"), cx).starts_with("harbor-web, stopped "));
}

#[gpui_kit::test]
fn a_connection_that_ends_is_stopped_and_does_not_come_back(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, "echo 'ssh: no route'; exit 255", true);
    assert_eq!(yard.flowing(cx), Flowing::StoppedWithTheWindow);
    let told = "harbor-web, stopped while the window was closed";
    assert_eq!(label(ids::far_log("harbor-web"), cx), told);
    press(ids::far_log("harbor-web"), cx);
    press(ids::far_log_act("harbor-web"), cx);
    wait_until(cx, "the connection to end", |cx| {
        frame(cx);
        matches!(yard.flowing(cx), Flowing::StoppedAt(_))
    });
    let page = yard.view.read_with(cx, |view, _| view.page()).unwrap();
    let lines: Vec<&str> = page.lines.iter().map(|line| &*line.text).collect();
    assert_eq!(lines, ["ssh: no route"]);
    wait_until(cx, "the end to be kept", |_| !yard.kept()[0].was_on);

    press(ids::far_log_act("harbor-web"), cx);
    wait_until(cx, "the second connection to end", |cx| {
        frame(cx);
        matches!(yard.flowing(cx), Flowing::StoppedAt(_))
    });
    let tabs = yard.cockpit.read_with(cx, |cockpit, cx| {
        let session = cockpit.selected().unwrap();
        let tabs = cockpit.terminals().read(cx).tabs(session).iter();
        tabs.map(|tab| tab.name.clone()).collect::<Vec<_>>()
    });
    assert_eq!(tabs, ["harbor-web"], "the old tab makes room");
}

#[gpui_kit::test]
fn a_question_in_the_terminal_is_shown_on_its_row(cx: &mut TestAppContext) {
    let asks = "printf 'password: ' > /dev/tty; read -r word < /dev/tty; echo \"in\"; sleep 60";
    let (yard, cx) = yard(cx, asks, false);
    press(ids::far_log_act("harbor-web"), cx);
    wait_until(cx, "the question to be seen", |cx| {
        frame(cx);
        yard.flowing(cx) == Flowing::Asks
    });
    frame(cx);
    let told = "harbor-web, asks in its terminal";
    assert_eq!(label(ids::far_log("harbor-web"), cx), told);
    press(ids::far_log_act("harbor-web"), cx);
    let tab = yard.cockpit.read_with(cx, |cockpit, _| cockpit.panel_tab());
    assert_eq!(tab, PanelTab::Terminal);
}

#[gpui_kit::test]
fn a_held_panel_starts_the_log_of_its_own_project(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, "echo 'a line'; sleep 60", false);
    let there = yard.room.path().join("lagoon");
    fs::create_dir_all(&there).unwrap();
    let lagoon = Project::new("lagoon", &there);
    let other = session(&lagoon, "Tide tables", AgentStatus::Idle);
    let id = other.id;
    let held = yard.cockpit.update(cx, |cockpit, cx| {
        let told = [
            BusEvent::Project(Arc::new(lagoon)),
            BusEvent::Session(Arc::new(other)),
        ];
        cockpit.receive(told.into_iter().map(BusRecv::Event).collect(), cx);
        let held = cockpit.selected();
        cockpit.panel_stands_apart(true, cx);
        cockpit.keep_the_panel_with(held, cx);
        cockpit.open_session(id, cx);
        held.unwrap()
    });
    cx.update(|window, cx| {
        yard.cockpit.update(cx, |cockpit, cx| {
            cockpit.start_a_source("harbor-web", window, cx);
        });
    });
    wait_until(cx, "the log of the held panel", |cx| {
        frame(cx);
        yard.flowing(cx) == Flowing::Flows
    });
    yard.cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        assert_eq!(terminals.tabs(held).len(), 1);
        assert!(terminals.tabs(id).is_empty(), "the open chat runs nothing");
    });
}

#[gpui_kit::test]
fn a_list_that_cannot_be_read_is_not_written_over(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, "echo 'a line'", false);
    let folder = yard.room.path().join("home");
    let kept = folder.join("log-sources");
    let kept = kept.join(format!("{}.toml", yard.project));
    assert!(kept.exists());
    let broken = "[[sources]\nname = \"harbor-web\"\n";
    fs::write(&kept, broken).unwrap();
    let again = cx.update(|_, cx| {
        let terminals = yard.cockpit.read(cx).terminals().clone();
        cx.new(|cx| Sources::new(terminals, cx))
    });
    again.update(cx, |again, cx| {
        again.use_home(folder);
        again.look(yard.project, cx);
    });
    wait_until(cx, "the list to be found broken", |cx| {
        again.read_with(cx, |again, _| again.unread(yard.project).is_some())
    });
    again.update(cx, |again, cx| {
        let another = LogSource::new("harbor-db", "echo 'b'").unwrap();
        again.keep(yard.project, another, cx);
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&kept).unwrap(), broken);
}

#[gpui_kit::test]
fn the_row_of_a_server_is_whole_over_its_log(cx: &mut TestAppContext) {
    let says = "for word in amber birch cedar delta ember fjord grove heron iris jade kelp lotus; \
                do echo \"ERROR $word failed\"; echo '    at charge (pay.js:9)'; done; sleep 60";
    let (yard, cx) = yard(cx, says, false);
    let services = ["db", "api", "storage"].map(|name| {
        let mut service = service(name, Condition::Healthy);
        service.ports = vec![port(9000, 9000, true)];
        service
    });
    yard.view
        .update(cx, |view, cx| view.hears(shown(services.to_vec()), cx));
    frame(cx);
    assert!(is_there(ids::service("storage"), cx));
    press(ids::far_log("harbor-web"), cx);
    press(ids::far_log_act("harbor-web"), cx);
    wait_until(cx, "the errors to come", |cx| {
        frame(cx);
        let page = yard.view.read_with(cx, |view, _| view.page());
        page.is_some_and(|page| page.groups.len() == 12)
    });
    let _here = here(Tongue::Kazakh);
    for (percent, wide, high) in [(100, 880., 684.), (130, 880., 684.), (130, 1440., 900.)] {
        cx.update(|window, cx| {
            text_size::follow(TextSize::nearest(percent), cx);
            window.refresh();
        });
        cx.simulate_resize(size(px(wide), px(high)));
        frame(cx);
        frame(cx);
        cx.update(|window, _| {
            let list = window.find(ids::SERVICES_SCROLL).bounds();
            let row = window.find(ids::far_log("harbor-web")).bounds();
            let log = window.find(ids::SERVICE_LOG).bounds();
            let told = format!("{percent} %, {wide}x{high}: {row:?} in {list:?}, log {log:?}");
            assert!(
                row.top() >= list.top() && row.bottom() <= list.bottom(),
                "{told}"
            );
            assert!(row.size.height >= px(40.), "{told}");
            assert!(log.size.height >= px(96.), "{told}");
        });
    }
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}
