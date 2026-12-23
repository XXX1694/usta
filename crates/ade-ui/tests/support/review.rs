use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;

use ade_core::{AgentKind, Project, ProjectId, SessionId};
use ade_ui::Shell;
use ade_ui::cockpit::{Choices, Cockpit, GitView, PanelTab};
use gpui_kit::{Entity, VisualTestContext};

use super::repo::{Repo, lines};
use super::{cockpit, frame, use_plain_shell, wait_until};

pub const FILE: &str = "src/notes.txt";

pub struct Desk {
    pub repo: Repo,
    pub cockpit: Entity<Cockpit>,
    pub project: ProjectId,
    pub session: SessionId,
}

impl Desk {
    pub fn view(&self, cx: &mut VisualTestContext) -> Option<Arc<GitView>> {
        self.cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(self.session)?;
            cockpit.git_of(session).cloned()
        })
    }

    pub fn wait_for(
        &self,
        cx: &mut VisualTestContext,
        what: &str,
        done: impl Fn(&GitView) -> bool,
    ) -> Arc<GitView> {
        wait_until(cx, what, |cx| self.view(cx).is_some_and(|view| done(&view)));
        self.view(cx).unwrap()
    }

    pub fn write(
        &self,
        cx: &mut VisualTestContext,
        path: &str,
        content: &str,
        hunks: usize,
    ) -> Arc<GitView> {
        self.repo.write(path, content);
        self.wait_for(cx, "the edit to show", |view| {
            view.files
                .iter()
                .any(|file| file.path == path && file.hunks.len() == hunks)
        })
    }

    pub fn edit(&self, cx: &mut VisualTestContext) -> Arc<GitView> {
        let edited = lines(30)
            .replace("line 2\n", "line two\n")
            .replace("line 27\n", "line 27\nline 27 and a half\n");
        self.write(cx, FILE, &edited, 2)
    }

    pub fn said(&self, cx: &mut VisualTestContext) -> String {
        self.note(cx).map(|(text, _)| text).unwrap_or_default()
    }

    pub fn hook(&self, name: &str, body: &str) {
        let path = self.repo.root.join(".git/hooks").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    pub fn note(&self, cx: &mut VisualTestContext) -> Option<(String, bool)> {
        self.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .git_note(self.session)
                .map(|note| (note.text.clone(), note.failed()))
        })
    }

    pub fn details(&self, cx: &mut VisualTestContext) -> String {
        self.cockpit.read_with(cx, |cockpit, _| {
            let fault = cockpit
                .git_note(self.session)
                .and_then(|note| note.fault.as_ref());
            fault
                .and_then(|fault| fault.details())
                .unwrap_or_default()
                .to_owned()
        })
    }

    pub fn busy(&self, cx: &mut VisualTestContext) -> bool {
        self.cockpit
            .read_with(cx, |cockpit, _| cockpit.git_busy(self.session))
    }

    pub fn wait_for_git(&self, cx: &mut VisualTestContext) {
        wait_until(cx, "git to finish", |cx| !self.busy(cx));
        frame(cx);
    }

    pub fn start_another(&self, cx: &mut VisualTestContext) -> SessionId {
        start(&self.cockpit, self.project, cx)
    }

    pub fn open(&self, session: SessionId, cx: &mut VisualTestContext) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.open_session(session, cx));
        frame(cx);
    }
}

fn start(cockpit: &Entity<Cockpit>, project: ProjectId, cx: &mut VisualTestContext) -> SessionId {
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let session = cockpit
                .start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
                .expect("the project exists, so the session starts");
            cockpit.show_panel(PanelTab::Changes, cx);
            session
        })
    });
    frame(cx);
    session
}

pub fn desk(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Desk {
    use_plain_shell(shell, cx);
    let repo = Repo::new();
    repo.write(FILE, &lines(30));
    repo.commit_all("notes");
    let cockpit = cockpit(shell, cx);
    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor", &repo.root), cx)
    });
    let session = start(&cockpit, project, cx);
    let desk = Desk {
        repo,
        cockpit,
        project,
        session,
    };
    desk.wait_for(cx, "the repository to be read", |_| true);
    desk
}
