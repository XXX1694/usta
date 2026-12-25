use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Project, ProjectId, Surface, TaskSession};
use ade_services::{Condition, News, Port, Seen, Service};
use ade_ui::Shell;
use ade_ui::cockpit::{Cockpit, PanelTab};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext};

use super::{cockpit, feed, frame, open, open_session, session};

pub struct Desk {
    pub shell: Entity<Shell>,
    pub cockpit: Entity<Cockpit>,
    pub project: ProjectId,
    pub open: TaskSession,
}

pub fn service(name: &str, condition: Condition) -> Service {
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

pub fn port(published: u16, target: u16, is_open_to_the_network: bool) -> Port {
    Port {
        published,
        target,
        is_open_to_the_network,
    }
}

pub fn shown(services: Vec<Service>) -> News {
    News::Seen(Arc::new(Seen {
        services,
        ..Seen::default()
    }))
}

pub fn desk<'a>(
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
    pub fn pretends(&self, news: News, cx: &mut VisualTestContext) {
        let (project, file) = (self.project, PathBuf::from("/work/harbor/compose.yaml"));
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.pretend_services(project, file, news, cx);
            cockpit.show_services(cx);
        });
        frame(cx);
    }
}

pub fn is_there(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

pub fn label(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> String {
    let id = id.into();
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}
