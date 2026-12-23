use std::path::{Path, PathBuf};

use ade_core::{AgentKind, AgentStatus, Project, ProjectId, SessionId};
use ade_git::CommitId;
use ade_ui::Shell;
use ade_ui::cockpit::{Choices, Cockpit, SlotStart};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, VisualTestContext};
use tempfile::TempDir;

use super::repo::{Repo, git};
use super::{cockpit, frame, use_plain_shell, wait_until};

pub struct Desk {
    pub repo: Repo,
    pub home: TempDir,
    pub cockpit: Entity<Cockpit>,
    pub project: ProjectId,
}

impl Desk {
    pub fn pool(&self) -> PathBuf {
        self.repo.base.join("worktrees")
    }

    pub fn start(&self, branch: &str, cx: &mut VisualTestContext) -> bool {
        self.start_from(branch, None, cx)
    }

    pub fn start_from(
        &self,
        branch: &str,
        from: Option<CommitId>,
        cx: &mut VisualTestContext,
    ) -> bool {
        cx.update(|window, cx| {
            self.cockpit.update(cx, |cockpit, cx| {
                let wanted = SlotStart {
                    project: self.project,
                    choices: Choices::default().of(AgentKind::Shell),
                    branch: branch.to_owned(),
                    from,
                    setup: false,
                };
                cockpit.start_in_slot(wanted, window, cx)
            })
        })
    }

    pub fn started(
        &self,
        after: Option<SessionId>,
        cx: &mut VisualTestContext,
    ) -> (SessionId, PathBuf) {
        let newest = |cx: &mut VisualTestContext| {
            self.cockpit.read_with(cx, |cockpit, _| {
                cockpit
                    .selected_session()
                    .filter(|session| session.slot.is_some() && Some(session.id) != after)
                    .map(|session| (session.id, session.project_root.clone()))
            })
        };
        wait_until(cx, "the session to start in a worktree", |cx| {
            newest(cx).is_some()
        });
        newest(cx).unwrap()
    }

    pub fn finish(&self, session: SessionId, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
            window.input("exit", cx);
            window.press("enter", cx);
        });
        wait_until(cx, "the session to end", |cx| {
            self.cockpit.read_with(cx, |cockpit, _| {
                cockpit.state().session(session).unwrap().agent_status == AgentStatus::Done
            })
        });
    }

    pub fn problem(&self, cx: &mut VisualTestContext) -> Option<String> {
        self.cockpit.read_with(cx, |cockpit, _| {
            cockpit.slot_problem(self.project).map(str::to_owned)
        })
    }
}

pub fn desk(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Desk {
    use_plain_shell(shell, cx);
    let repo = Repo::new();
    repo.write(".gitignore", "cache/\nsetup.log\n");
    repo.write("cache/warm.bin", "warm\n");
    repo.write("src/app.txt", "app\n");
    repo.commit_all("project");
    let home = TempDir::new().unwrap();
    let cockpit = cockpit(shell, cx);
    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.use_home(home.path().to_path_buf(), cx);
        cockpit.use_worktrees(Some(repo.base.join("worktrees")));
        cockpit.register_project(Project::new("harbor", &repo.root), cx)
    });
    frame(cx);
    Desk {
        repo,
        home,
        cockpit,
        project,
    }
}

pub fn branch_of(folder: &Path) -> String {
    git(folder, &["rev-parse", "--abbrev-ref", "HEAD"])
}

pub fn quitting_agent(shell: &Entity<Shell>, folder: &Path, cx: &mut VisualTestContext) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let script = folder.join("quitting-agent");
    let body = concat!(
        "#!/bin/sh\n",
        "printf '%s\\n' \"$*\" > \"$0.args\"\n",
        "pwd > \"$0.folder\"\n",
        "printf 'ready\\n'\n",
        "read line\n",
    );
    std::fs::write(&script, body).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let program = script.to_string_lossy().into_owned();
    cockpit(shell, cx).update(cx, |cockpit, cx| {
        cockpit
            .terminals()
            .update(cx, |terminals, _| terminals.set_shell(program));
    });
    script
}
