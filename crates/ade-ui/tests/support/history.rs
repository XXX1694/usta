use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, ProjectId, TaskSession};
use ade_git::{CommitId, History};
use ade_ui::Shell;
use ade_ui::cockpit::Cockpit;
use gpui_kit::{Entity, VisualTestContext};

use super::repo::Repo;
use super::{cockpit, feed, frame, session, wait_until};

pub struct Told {
    pub repo: Repo,
    pub cockpit: Entity<Cockpit>,
    pub project: ProjectId,
    pub session: TaskSession,
}

pub fn told(shell: &Entity<Shell>, repo: Repo, cx: &mut VisualTestContext) -> Told {
    cx.executor().allow_parking();
    let harbor = ade_core::Project::new("harbor", &repo.root);
    let session = session(&harbor, "Basket total", AgentStatus::Idle);
    let project = harbor.id;
    feed(
        shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(session.clone())),
        ],
    );
    Told {
        repo,
        cockpit: cockpit(shell, cx),
        project,
        session,
    }
}

pub fn show_commits(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    set_commits(shell, true, cx);
}

pub fn fold_commits(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    set_commits(shell, false, cx);
}

fn set_commits(shell: &Entity<Shell>, shown: bool, cx: &mut VisualTestContext) {
    let sidebar = shell.read_with(cx, |shell, _| shell.sidebar().clone());
    sidebar.update(cx, |sidebar, cx| sidebar.show_commits(shown, cx));
    settle(cx);
}

pub fn history(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<Arc<History>> {
    let chronicle = shell.read_with(cx, |shell, _| shell.chronicle().clone());
    chronicle.read_with(cx, |chronicle, _| chronicle.history())
}

pub fn wait_for_commits(
    shell: &Entity<Shell>,
    count: usize,
    cx: &mut VisualTestContext,
) -> Arc<History> {
    wait_until(cx, "the history to be read", |cx| {
        history(shell, cx).is_some_and(|told| told.is_whole() && told.len() == count)
    });
    history(shell, cx).unwrap()
}

pub fn settle(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(450));
    frame(cx);
}

pub fn id(history: &History, at: usize) -> CommitId {
    history.commit(at).unwrap().id
}
