use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{AgentStatus, ProjectId, TaskSession};
use ade_services::{Docker, News, Page, Place, compose_file};
use gpui_kit::{AppContext as _, Context, Task};

use super::{Cockpit, PanelTab};
use crate::closed::Part;

pub type FindsDocker = Arc<dyn Fn() -> Option<Docker> + Send + Sync>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Chosen {
    #[default]
    No,
    UntilTheNextMessage,
    UntilTheAgentActs,
}

#[derive(Default)]
pub(super) struct Services {
    finds: Option<FindsDocker>,
    pretended: HashMap<ProjectId, News>,
    logs: HashMap<(ProjectId, String), Arc<Page>>,
    files: HashMap<ProjectId, PathBuf>,
    looked_in: Option<ProjectId>,
    chosen: Chosen,
    _looks: Option<Task<()>>,
}

impl Services {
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
    pub fn may_ask_docker(&mut self) {
        self.services.finds = Some(Arc::new(Docker::locate));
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
        project.is_some_and(|project| self.compose_file_of(project.id).is_some())
    }

    pub fn services_shown(&self) -> Option<ProjectId> {
        let session = self.selected_session()?;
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

    pub fn look_for_services(&mut self, is_shown: bool, cx: &mut Context<Self>) {
        let may_look = is_shown && Part::Links.is_open() && self.services.finds.is_some();
        let wanted = self.selected_project().filter(|_| may_look).cloned();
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
