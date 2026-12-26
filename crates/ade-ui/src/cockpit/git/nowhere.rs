use std::collections::HashMap;
use std::path::Path;

use ade_core::{AgentStatus, ProjectId, SessionId, TaskSession};
use gpui_kit::{AppContext as _, Context, Task};

use crate::cockpit::{Cockpit, PanelTab};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentNowhere {
    pub base: String,
    pub commits: usize,
}

#[derive(Default)]
pub(super) struct Nowhere {
    found: HashMap<ProjectId, SentNowhere>,
    looks: HashMap<ProjectId, Task<()>>,
}

impl Cockpit {
    pub fn sent_nowhere(&self, project: ProjectId) -> Option<&SentNowhere> {
        self.gits.nowhere.found.get(&project)
    }

    pub(crate) fn all_sent_nowhere(&self) -> Vec<(ProjectId, String, SentNowhere)> {
        let projects = self.state.projects().iter();
        let found = projects.filter_map(|project| {
            let found = self.sent_nowhere(project.id)?.clone();
            let is_changing = self
                .who_works_in_the_folder_of(project.id)
                .any(|session| session.agent_status == AgentStatus::Working);
            (!is_changing).then(|| (project.id, project.name.clone(), found))
        });
        found.collect()
    }

    fn who_works_in_the_folder_of(&self, project: ProjectId) -> impl Iterator<Item = &TaskSession> {
        let root = self.state.project(project).map(|project| &project.root);
        let sessions = self.state.sessions().iter().map(|session| &**session);
        sessions.filter(move |session| root == Some(&session.project_root))
    }

    fn session_in_the_folder_of(&self, project: ProjectId) -> Option<SessionId> {
        let there = self.who_works_in_the_folder_of(project);
        let there = there.filter(|session| self.git_of(session).is_some());
        let last = there.max_by_key(|session| session.updated_at)?;
        Some(last.id)
    }

    pub fn opens_what_was_sent_nowhere(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        match self.session_in_the_folder_of(project) {
            Some(session) => {
                self.open_session(session, cx);
                self.show_panel(PanelTab::Changes, cx);
            }
            None => self.open_project(project, cx),
        }
    }

    pub(super) fn looks_what_was_sent_nowhere(&mut self, root: &Path, cx: &mut Context<Self>) {
        let mut sessions = self.state.sessions().iter();
        let project = sessions.find(|session| session.project_root == root);
        let Some(project) = project.and_then(|session| session.project_id) else {
            return;
        };
        let tracked = self.gits.roots.get(root);
        let view = tracked.and_then(|tracked| tracked.view.as_ref());
        let base = view.filter(|view| view.remote);
        let Some(base) = base.and_then(|view| view.base.clone()) else {
            return;
        };
        let (folder, asked) = (root.to_owned(), base.clone());
        let counted =
            cx.background_spawn(async move { ade_git::commits_sent_nowhere(&folder, &asked) });
        let looks = cx.spawn(async move |this, cx| {
            let commits = counted.await.unwrap_or_else(|error| {
                tracing::warn!(kind = %error.in_short(), "the commits that are only here were not counted");
                0
            });
            this.update(cx, |this, cx| {
                let found = (commits > 0).then_some(SentNowhere { base, commits });
                this.knows_what_was_sent_nowhere(project, found, cx);
            })
            .ok();
        });
        self.gits.nowhere.looks.insert(project, looks);
    }

    pub(crate) fn stages_a_commit_sent_nowhere(&mut self, cx: &mut Context<Self>) {
        let shown = self.shown_session().and_then(|id| self.state.session(id));
        let Some(project) = shown.and_then(|session| session.project_id) else {
            return;
        };
        let one = SentNowhere {
            base: "main".to_owned(),
            commits: 1,
        };
        self.knows_what_was_sent_nowhere(project, Some(one), cx);
    }

    fn knows_what_was_sent_nowhere(
        &mut self,
        project: ProjectId,
        found: Option<SentNowhere>,
        cx: &mut Context<Self>,
    ) {
        let known = &mut self.gits.nowhere.found;
        if known.get(&project) == found.as_ref() {
            return;
        }
        match found {
            Some(found) => known.insert(project, found),
            None => known.remove(&project),
        };
        cx.notify();
    }
}
