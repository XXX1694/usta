use std::collections::BTreeMap;
use std::sync::Arc;

use ade_core::{ProjectId, TaskSession};
use ade_git::{OnlyHere, Slot};
use gpui_kit::App;

use super::{SlotRow, Worktrees};
use crate::cockpit::Cockpit;
use crate::demo;

const BASE: &str = "main";

fn copy_of(index: u8, session: &TaskSession, (commits, ahead): (u32, u32)) -> SlotRow {
    SlotRow {
        slot: Slot {
            index,
            path: session.project_root.clone(),
            branch: session.branch.clone(),
            holder: Some(session.id.to_string()),
            dirty: commits == 0 && session.diff.files > 0,
            ahead,
            published: false,
            hides_edits: false,
            left_out: Vec::new(),
        },
        bytes: None,
        only_here: OnlyHere::default(),
    }
}

impl Cockpit {
    pub(crate) fn copies_to_show(&self, project: ProjectId, cx: &App) -> Arc<Worktrees> {
        if demo::is_here(cx) {
            return Arc::new(self.copies_of_the_scene(project));
        }
        self.worktrees(project).cloned().unwrap_or_default()
    }

    fn copies_of_the_scene(&self, project: ProjectId) -> Worktrees {
        let mut copies = BTreeMap::new();
        let sessions = self.state.sessions().iter();
        let ours = sessions.filter(|session| session.project_id == Some(project));
        for session in ours {
            if let Some(index) = session.slot {
                let commits = self.commits_pretended_by(session.id);
                let ahead = match self.has_pretended_a_merge() {
                    true => 0,
                    false => commits,
                };
                let copy = || copy_of(index, session, (commits, ahead));
                copies.entry(index).or_insert_with(copy);
            }
        }
        Worktrees {
            repository: true,
            has_commits: true,
            base: Some(BASE.to_owned()),
            slots: copies.into_values().collect(),
            ..Worktrees::default()
        }
    }
}
