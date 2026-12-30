use std::collections::HashMap;
use std::path::PathBuf;

use ade_bridge::greeting;
use ade_core::{AgentKind, ProjectId, QueueDraft, QueueStep};
use gpui_kit::{AppContext as _, Context, Task, Window};

use super::state::Change;
use super::{Choices, Cockpit};

pub(crate) struct PutBy {
    pub(crate) draft: QueueDraft,
    pub(crate) ticks: Option<Vec<bool>>,
    pub(crate) stays_one: bool,
}

#[derive(Default)]
pub(super) struct Unopened {
    known: HashMap<ProjectId, bool>,
    looks: Option<Task<()>>,
    put_by: Option<PutBy>,
}

impl Cockpit {
    pub fn claude_waits_to_be_opened_in(&self, project: ProjectId) -> bool {
        self.unopened.known.get(&project).copied().unwrap_or(false)
    }

    fn projects_of_the_queue(&self) -> Vec<ProjectId> {
        let waiting = self.state.queue().not_over();
        let waiting = waiting.filter(|task| task.step == QueueStep::Waiting);
        let mut projects: Vec<ProjectId> = Vec::new();
        for task in waiting {
            if !projects.contains(&task.project_id) {
                projects.push(task.project_id);
            }
        }
        projects
    }

    pub fn first_unopened_of_the_queue(&self) -> Option<(ProjectId, String)> {
        let mut projects = self.projects_of_the_queue().into_iter();
        let found = projects.find(|project| self.claude_waits_to_be_opened_in(*project))?;
        let project = self.state.project(found)?;
        Some((found, project.name.clone()))
    }

    pub fn looks_where_claude_was_opened(
        &mut self,
        also: Option<ProjectId>,
        cx: &mut Context<Self>,
    ) {
        let Some(file) = self.links.config.clone() else {
            return;
        };
        let projects = self.projects_of_the_queue().into_iter().chain(also);
        let roots = projects.filter_map(|id| {
            let project = self.state.project(id)?;
            Some((id, project.root.clone()))
        });
        let roots: Vec<(ProjectId, PathBuf)> = roots.collect();
        if roots.is_empty() {
            return;
        }
        self.unopened.looks = Some(cx.spawn(async move |this, cx| {
            let looks = async move {
                let found = roots.into_iter();
                found
                    .map(|(id, root)| (id, greeting(&file, &root).is_some()))
                    .collect::<Vec<_>>()
            };
            let found = cx.background_spawn(looks).await;
            this.update(cx, |this, cx| {
                for (project, waits) in found {
                    this.learns_whether_it_waits(project, waits, cx);
                }
            })
            .ok();
        }));
    }

    pub(super) fn learns_whether_it_waits(
        &mut self,
        project: ProjectId,
        waits: bool,
        cx: &mut Context<Self>,
    ) {
        if self.unopened.known.insert(project, waits) != Some(waits) {
            cx.notify();
        }
    }

    pub(super) fn follow_the_queue(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        if changes.contains(&Change::Queue) {
            self.knows_the_issues_of_the_queue();
        }
        let is_new = |project: &ProjectId| !self.unopened.known.contains_key(project);
        let has_a_new_one = self.projects_of_the_queue().iter().any(is_new);
        if changes.contains(&Change::Queue) && has_a_new_one {
            self.looks_where_claude_was_opened(None, cx);
        }
    }

    pub fn opens_claude_in(
        &mut self,
        project: ProjectId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let choices = Choices::default().of(AgentKind::Claude);
        if self.start_session(project, choices, window, cx).is_some() {
            self.show_agent_terminal(window, cx);
        }
    }

    pub(crate) fn puts_the_draft_by(&mut self, put_by: PutBy) {
        self.unopened.put_by = Some(put_by);
    }

    pub(crate) fn takes_the_draft_put_by(&mut self) -> Option<PutBy> {
        self.unopened.put_by.take()
    }
}
