use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Project, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_ui::Shell;
use ade_ui::cockpit::Cockpit;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::repo::Repo;
use crate::support::{cockpit, feed, frame, open, session, trace, wait_until};

const MENU: &str = "menu.js";

struct Desk<'a> {
    shell: Entity<Shell>,
    view: Entity<Cockpit>,
    repo: Repo,
    project: Project,
    sessions: [TaskSession; 2],
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let repo = Repo::new();
    repo.write(MENU, "espresso\nlatte\n");
    repo.commit_all("The first page");
    let project = Project::new("harbor", &repo.root);
    let sessions = ["Add raf", "Raise the latte"]
        .map(|title| session(&project, title, AgentStatus::ReadyForReview));
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let view = cockpit(&shell, cx);
    let told = sessions.clone().map(|it| BusEvent::Session(Arc::new(it)));
    let project_told = BusEvent::Project(Arc::new(project.clone()));
    feed(
        &shell,
        cx,
        std::iter::once(project_told).chain(told).collect(),
    );
    let mut desk = Desk {
        shell,
        view,
        repo,
        project,
        sessions,
        cx,
    };
    desk.sees_files(0);
    desk
}

impl Desk<'_> {
    fn sees_files(&mut self, count: usize) {
        let (view, id) = (self.view.clone(), self.sessions[0].id);
        wait_until(self.cx, "git to be read", |cx| {
            view.read_with(cx, |view, _| {
                let session = view.state().session(id).unwrap();
                let git = view.git_of(session);
                git.is_some_and(|git| git.files.len() == count)
            })
        });
        frame(self.cx);
    }

    fn edits(&mut self, who: usize, text: &str) {
        self.repo.write(MENU, text);
        let path = self.repo.root.join(MENU);
        let edit: TraceEvent = trace(&self.sessions[who], TraceKind::FileEdit, "Edited menu.js")
            .with_payload(TracePayload::FileEdit {
                path: path.to_str().unwrap().to_owned(),
                added: 1,
                removed: 0,
                diff: String::new(),
            });
        let told = BusEvent::Trace(Arc::new(edit.finished()));
        feed(&self.shell, self.cx, vec![told]);
        self.sees_files(1);
    }

    fn is_mixed(&mut self, who: usize) -> bool {
        let id = self.sessions[who].id;
        self.view
            .read_with(self.cx, |view, _| view.fault_of_sharing(id).is_some())
    }

    fn neighbour(&mut self) -> Option<String> {
        self.view.read_with(self.cx, |view, _| {
            view.agent_in(self.project.id).map(|it| it.title.clone())
        })
    }
}

#[gpui_kit::test]
fn who_has_finished_and_committed_mixes_with_nobody(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.edits(0, "espresso\nlatte\nraf\n");
    desk.repo.commit_all("Add raf");
    desk.sees_files(0);
    desk.edits(1, "espresso\nlatte 1500\nraf\n");
    assert!(!desk.is_mixed(0) && !desk.is_mixed(1), "raf is committed");
    assert_eq!(desk.neighbour(), None, "nobody works there now");

    let mut works = desk.sessions[1].clone();
    works.agent_status = AgentStatus::Working;
    works.touch();
    let told = BusEvent::Session(Arc::new(works));
    feed(&desk.shell, desk.cx, vec![told]);
    assert_eq!(desk.neighbour().as_deref(), Some("Raise the latte"));
}

#[gpui_kit::test]
fn two_changes_of_one_file_that_wait_for_a_commit_are_mixed(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.edits(0, "espresso\nlatte\nraf\n");
    desk.edits(1, "espresso\nlatte 1500\nraf\n");
    assert!(desk.is_mixed(0) && desk.is_mixed(1));
}
