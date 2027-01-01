use ade_bridge::Health;
use ade_core::SessionId;
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;
use super::at_work::GitWork;
use super::review::GitNote;
use crate::fault::{Doing, about_git};

impl Cockpit {
    pub fn begin_git(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let Some(known) = self.state.session(session) else {
            return;
        };
        let (root, project) = (known.project_root.clone(), known.project_id);
        if !self.begin_review(&root, Some(GitWork::Commit)) {
            return;
        }
        let doing = Doing {
            root: root.clone(),
            session: Some(session),
            action: None,
        };
        let begun = cx.background_spawn(async move {
            ade_git::begin(&doing.root).map_err(|error| about_git(&error, &doing))
        });
        cx.spawn(async move |this, cx| {
            let begun = begun.await;
            this.update(cx, |this, cx| {
                this.finish_review(&root, begun.err().map(GitNote::of), cx);
                this.track(root, cx);
                if let Some(project) = project {
                    if this.hook_health(project) == Some(Health::Installed) {
                        this.keeps_hooks_up(project, cx);
                    }
                    this.review_worktrees(project, false, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
