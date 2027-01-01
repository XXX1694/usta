use std::path::Path;
use std::sync::Arc;

use ade_core::{BusEvent, Project, ProjectId, SessionChange, SessionId, StoreAsk};
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;

impl Cockpit {
    pub fn rehouse(
        &mut self,
        moved: ProjectId,
        found: Project,
        old_stands: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(known) = self.state.project(moved).cloned() else {
            return false;
        };
        let taken = self.state.project_at(&found.root);
        if taken.is_some_and(|other| other.id != moved) {
            return false;
        }
        let (old, new) = (known.root.clone(), found.root.clone());
        let old_stands = old_stands && old != new;
        let mut project = Project::clone(&known);
        if named_after(&project, &old) {
            project.name = found.name;
        }
        project.root = found.root;
        project.stack = found.stack;
        project.surfaces = found.surfaces;
        project.touch();
        self.dispatch(BusEvent::Project(Arc::new(project)), cx);
        let stay = match old_stands {
            true => self.who_works_in(moved, &old),
            false => Vec::new(),
        };
        if old_stands && stay.is_empty() {
            self.drop_hooks(old.clone(), self.hooks.clone(), cx);
        }
        self.take_sessions_along(moved, &old, &new, stay, cx);
        self.grounds.begins_anew(moved);
        self.reviewed.insert(moved);
        match self.grounds.was_left(moved) {
            true => self.stays_out_of(moved, cx),
            false => self.install_hooks(moved, cx),
        }
        self.refresh_setup(moved, cx);
        self.follow_git(&[], cx);
        cx.notify();
        true
    }

    fn who_works_in(&self, project: ProjectId, root: &Path) -> Vec<SessionId> {
        let sessions = self.state.active_sessions();
        sessions
            .filter(|session| session.project_id == Some(project))
            .filter(|session| session.project_root == root)
            .map(|session| session.id)
            .collect()
    }

    fn take_sessions_along(
        &mut self,
        project: ProjectId,
        old: &Path,
        new: &Path,
        stay: Vec<SessionId>,
        cx: &mut Context<Self>,
    ) {
        let along: Vec<SessionId> = self
            .state
            .sessions()
            .iter()
            .filter(|session| session.project_id == Some(project) && session.project_root == old)
            .filter(|session| !stay.contains(&session.id))
            .map(|session| session.id)
            .collect();
        let moved = SessionChange::Root(new.to_owned());
        for id in along {
            self.change(id, &moved, cx);
        }
        let pen = self.pen.clone();
        let pool = self.worktrees_home();
        let (old, new) = (old.to_owned(), new.to_owned());
        cx.background_spawn(async move {
            if let Some(pen) = pen {
                let ask = StoreAsk::Rehouse {
                    project,
                    old: old.clone(),
                    new: new.clone(),
                    stay,
                };
                if let Err(error) = pen.writes(ask).await {
                    tracing::warn!(%error, "older sessions still name the old folder");
                }
            }
            if let Some(pool) = pool
                && let Err(error) = ade_git::rehouse(&new, &pool)
            {
                tracing::warn!(kind = %error.in_short(), "the worktrees did not find the moved project");
            }
        })
        .detach();
    }
}

fn named_after(project: &Project, root: &Path) -> bool {
    root.file_name()
        .is_some_and(|name| name.to_string_lossy() == project.name)
}
