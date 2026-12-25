use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{AgentStatus, ProjectId, SessionId, TaskSession};
use ade_project::Approvals;
use ade_services::{Docker, News, Order, Page, Place, compose_file};
use gpui_kit::{App, AppContext as _, Context, Entity, Task, Window};

use super::{Cockpit, PanelTab};
use crate::closed::Part;
use crate::connections::Connections;
use crate::sources::{Place as SourcePlace, Sources};
use crate::terminals::{SERVICE_SHELL_TAB, SERVICES_TAB, Terminals};

pub type FindsDocker = Arc<dyn Fn() -> Option<Docker> + Send + Sync>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Chosen {
    #[default]
    No,
    UntilTheNextMessage,
    UntilTheAgentActs,
}

pub(super) struct Services {
    sources: Entity<Sources>,
    connections: Entity<Connections>,
    finds: Option<FindsDocker>,
    pretended: HashMap<ProjectId, News>,
    logs: HashMap<(ProjectId, String), Arc<Page>>,
    files: HashMap<ProjectId, PathBuf>,
    with_logs: HashSet<ProjectId>,
    looked_in: Option<ProjectId>,
    chosen: Chosen,
    _looks: Option<Task<()>>,
}

impl Services {
    pub(super) fn beside(terminals: &Entity<Terminals>, cx: &mut Context<Cockpit>) -> Self {
        let sources = cx.new(|cx| Sources::new(terminals.clone(), cx));
        cx.observe(&sources, |cockpit, _, cx| cockpit.follow_the_sources(cx))
            .detach();
        let connections = cx.new(|_| Connections::default());
        cx.observe(&connections, |_, _, cx| cx.notify()).detach();
        Self {
            sources,
            connections,
            finds: None,
            pretended: HashMap::new(),
            logs: HashMap::new(),
            files: HashMap::new(),
            with_logs: HashSet::new(),
            looked_in: None,
            chosen: Chosen::No,
            _looks: None,
        }
    }

    pub(super) fn a_message_went(&mut self) {
        if self.chosen == Chosen::UntilTheNextMessage {
            self.chosen = Chosen::UntilTheAgentActs;
        }
    }

    pub(super) fn the_agent_acts(&mut self) {
        if self.chosen == Chosen::UntilTheAgentActs {
            self.chosen = Chosen::No;
        }
    }

    pub(super) fn is_left(&mut self) {
        self.chosen = Chosen::No;
    }
}

impl Cockpit {
    pub fn sources(&self) -> &Entity<Sources> {
        &self.services.sources
    }

    pub fn connections(&self) -> &Entity<Connections> {
        &self.services.connections
    }

    pub fn may_ask_docker(&mut self, cx: &mut Context<Self>) {
        self.services.finds = Some(Arc::new(Docker::locate));
        let connections = &self.services.connections;
        connections.update(cx, |connections, _| connections.may_look_around());
    }

    pub fn use_docker(&mut self, finds: FindsDocker, cx: &mut Context<Self>) {
        self.services.finds = Some(finds);
        cx.notify();
    }

    pub fn docker(&self) -> Option<FindsDocker> {
        self.services.finds.clone()
    }

    pub fn pretend_services(
        &mut self,
        project: ProjectId,
        file: PathBuf,
        news: News,
        cx: &mut Context<Self>,
    ) {
        self.services.files.insert(project, file);
        self.services.pretended.insert(project, news);
        cx.notify();
    }

    pub fn pretended_services(&self, project: ProjectId) -> Option<&News> {
        self.services.pretended.get(&project)
    }

    pub fn pretend_a_log(&mut self, project: ProjectId, service: &str, page: Page) {
        let place = (project, service.to_owned());
        self.services.logs.insert(place, Arc::new(page));
    }

    pub fn pretended_log(&self, project: ProjectId, service: &str) -> Option<Arc<Page>> {
        let place = (project, service.to_owned());
        self.services.logs.get(&place).cloned()
    }

    pub fn compose_file_of(&self, project: ProjectId) -> Option<&Path> {
        let file = self.services.files.get(&project)?;
        Part::Links.is_open().then_some(file.as_path())
    }

    pub fn has_services(&self, session: &TaskSession) -> bool {
        let project = self.state.project_of(session);
        project.is_some_and(|project| {
            let has_logs = Part::Links.is_open() && self.services.with_logs.contains(&project.id);
            has_logs || self.compose_file_of(project.id).is_some()
        })
    }

    pub(super) fn follow_the_sources(&mut self, cx: &mut Context<Self>) {
        let with_logs = self.services.sources.read(cx).have_logs();
        if self.services.with_logs != with_logs {
            self.services.with_logs = with_logs;
            cx.notify();
        }
    }

    pub fn start_a_source(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.selected_session();
        let known = session.and_then(|session| Some((session.id, session.project_id?)));
        let Some((session, project)) = known else {
            return;
        };
        let Some(root) = self.state.project(project).map(|known| known.root.clone()) else {
            return;
        };
        let place = SourcePlace {
            project,
            name: name.to_owned(),
        };
        self.services.sources.update(cx, |sources, cx| {
            sources.start(place, session, root, window, cx);
        });
    }

    pub fn show_the_terminal_of(&mut self, place: &SourcePlace, cx: &mut Context<Self>) {
        let Some((session, tab)) = self.services.sources.read(cx).tab(place) else {
            return;
        };
        self.open_session(session, cx);
        self.terminals
            .update(cx, |terminals, cx| terminals.select(session, tab, cx));
        self.show_panel(PanelTab::Terminal, cx);
    }

    pub fn services_shown(&self) -> Option<ProjectId> {
        let session = self.session_of_the_panel()?;
        let is_alone = || self.surfaces_of(session).is_empty();
        let project = session.project_id.filter(|_| self.has_services(session))?;
        (self.services.chosen != Chosen::No || is_alone()).then_some(project)
    }

    pub fn services_in_view(&self) -> Option<ProjectId> {
        let is_open = self.panel_tab() == PanelTab::Preview && self.panel_shown();
        let is_covered = self.commit_read().is_some();
        self.services_shown().filter(|_| is_open && !is_covered)
    }

    pub fn show_services(&mut self, cx: &mut Context<Self>) {
        self.services.chosen = Chosen::UntilTheNextMessage;
        cx.notify();
    }

    pub fn place_of_services(&self, project: ProjectId) -> Option<Place> {
        let root = &self.state.project(project)?.root;
        let sessions = self.state.sessions().iter();
        let copies = sessions
            .filter(|session| session.project_id == Some(project) && session.project_root != *root)
            .map(|session| session.project_root.clone());
        Some(Place::new(root, copies))
    }

    pub fn who_shares_services(&self, project: ProjectId) -> Vec<String> {
        let is_at_work = |session: &TaskSession| {
            let status = session.agent_status;
            matches!(status, AgentStatus::Working | AgentStatus::NeedsYou)
        };
        let sessions = self.state.sessions().iter();
        sessions
            .filter(|session| session.project_id == Some(project))
            .filter(|session| Some(session.id) != self.selected && is_at_work(session))
            .map(|session| session.shown_title().to_owned())
            .collect()
    }

    pub fn kept_approvals(&self) -> Option<Approvals> {
        self.home().map(|home| Approvals::at(&home))
    }

    fn runs_an_order(
        &mut self,
        session: SessionId,
        name: &'static str,
        order: &Order,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.state.session(session).is_none() {
            return false;
        }
        self.terminals.update(cx, |terminals, cx| {
            terminals.run_line(session, &order.folder, name, &order.line, window, cx);
        });
        true
    }

    pub fn run_a_service_order(
        &mut self,
        session: SessionId,
        order: &Order,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.runs_an_order(session, SERVICES_TAB, order, window, cx)
    }

    pub fn open_a_service_shell(
        &mut self,
        session: SessionId,
        order: &Order,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let runs = self.runs_an_order(session, SERVICE_SHELL_TAB, order, window, cx);
        self.turn_to_the_tab(session, SERVICE_SHELL_TAB, cx);
        self.show_panel(PanelTab::Terminal, cx);
        runs
    }

    fn turn_to_the_tab(&mut self, session: SessionId, name: &str, cx: &mut Context<Self>) {
        self.terminals.update(cx, |terminals, cx| {
            if let Some(tab) = terminals.named(session, name).map(|tab| tab.id) {
                terminals.select(session, tab, cx);
            }
        });
    }

    pub fn has_a_services_terminal(&self, session: SessionId, cx: &App) -> bool {
        let terminals = self.terminals.read(cx);
        terminals.named(session, SERVICES_TAB).is_some()
    }

    pub fn show_the_services_terminal(&mut self, cx: &mut Context<Self>) {
        if let Some(session) = self.panel_session() {
            self.turn_to_the_tab(session, SERVICES_TAB, cx);
        }
    }

    pub fn look_for_services(&mut self, is_shown: bool, cx: &mut Context<Self>) {
        let may_look = is_shown && Part::Links.is_open() && self.services.finds.is_some();
        let session = self.session_of_the_panel().filter(|_| may_look);
        let wanted = session.and_then(|session| self.state.project_of(session));
        let wanted = wanted.cloned();
        let project = wanted.as_ref().map(|project| project.id);
        if self.services.looked_in == project {
            return;
        }
        self.services.looked_in = project;
        self.services._looks = wanted.map(|project| {
            cx.spawn(async move |this, cx| {
                let id = project.id;
                let look = async move { compose_file(&project.root) };
                let found = cx.background_spawn(look).await;
                let told = this.update(cx, |this, cx| {
                    let known = this.services.files.get(&id);
                    let is_pretended = this.services.pretended.contains_key(&id);
                    if is_pretended || known == found.as_ref() {
                        return;
                    }
                    match found {
                        Some(file) => this.services.files.insert(id, file),
                        None => this.services.files.remove(&id),
                    };
                    cx.notify();
                });
                if told.is_err() {
                    tracing::debug!("the window closed before a compose file was found");
                }
            })
        });
    }
}
