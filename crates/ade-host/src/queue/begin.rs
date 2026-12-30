use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::{BridgeError, Health, Installer};
use ade_core::{
    BusEvent, MOST_COPIES, ProjectId, QueueNews, QueueReason, QueueStep, QueueTaskId, QueuedTask,
    RunWhy, SendWhy, SessionId, Store, TaskIssue, TaskPlace, TaskSession, began_its_copy,
    keep_their_copies,
};
use ade_git::{CommitId, GitError, Holders, Ports};
use ade_project::Approvals;
use ade_services::{Docker, Given};
use ade_words::Told;
use tokio::task::spawn_blocking;

use super::Word;
use super::drive::{Drive, said};
use crate::bases::OwnBases;
use crate::copies::{Named, Yard};
use crate::wire::Outfit;

pub(crate) struct Ready {
    root: PathBuf,
    slot: Option<u8>,
    branch: Option<String>,
    setup: Option<String>,
    port: Option<u16>,
    base: Given,
    head: Option<String>,
}

#[derive(Default)]
pub(crate) struct Copies {
    pub(super) heads: HashMap<QueueTaskId, String>,
    pub(super) env: HashMap<PathBuf, Vec<(String, String)>>,
    pub(super) without_a_base: HashSet<QueueTaskId>,
}

#[derive(Clone)]
struct Ground {
    yard: Yard,
    approvals: Approvals,
    project: ProjectId,
    session: SessionId,
    task: String,
    place: TaskPlace,
    from: Option<CommitId>,
    before: Option<TaskSession>,
    earlier: Vec<String>,
    in_use: Vec<String>,
    issue: Option<Box<TaskIssue>>,
    data: PathBuf,
}

fn brings_them_along(hooks: &Installer, root: &Path) -> bool {
    let is_linked = ade_project::look(root) == Some(ade_project::Ground::LinkedSettings);
    is_linked && hooks.health(root) != Health::Outdated
}

fn why_not(hooks: &Installer, root: &Path, error: &BridgeError) -> String {
    let file = Installer::settings_path(root);
    match ade_project::look(root) {
        Some(ade_project::Ground::BrokenSettings { line, said }) => {
            format!("{}, line {line}: {said}", file.display())
        }
        Some(ade_project::Ground::LinkedSettings) if hooks.health(root) == Health::Outdated => {
            format!(
                "{error}. The file behind it holds lines of an older Usta. Take every hook that \
                 names usta-hook out of it, or put a file in the place of the link, then \
                 start the task again."
            )
        }
        _ => error.to_string(),
    }
}

fn not_ready(error: &GitError) -> QueueReason {
    match error {
        GitError::PoolFull | GitError::PoolKeeps => QueueReason::NoSpace,
        other => QueueReason::Copy(other.to_string()),
    }
}

impl Ground {
    fn is_prepared(&self) -> Result<Ready, QueueReason> {
        let ready = self.has_its_folder()?;
        if let Some(issue) = &self.issue {
            super::issue::is_given(issue, (&self.data, &self.yard.root), self.session)?;
        }
        Ok(ready)
    }

    fn has_its_folder(&self) -> Result<Ready, QueueReason> {
        let in_use = Holders::now(self.in_use.clone());
        let equipped = match (self.place, &self.before) {
            (TaskPlace::Main, _) => return self.is_the_main_folder(),
            (TaskPlace::NewCopy, _) => {
                let named = Named {
                    task: &self.task,
                    offered: self.issue.as_ref().map(|issue| issue.branch.as_str()),
                    ..Named::default()
                };
                self.yard
                    .prepares(self.session, (named, self.from), &in_use)
            }
            (TaskPlace::SameCopy(_), Some(before)) => {
                let Some(slot) = before.slot else {
                    return self.is_the_folder_of(before);
                };
                let (own, branch) = (self.session.to_string(), before.branch.as_deref());
                let branch = branch.unwrap_or_default();
                self.yard.reclaims(slot, (&own, &self.earlier), branch)
            }
            (TaskPlace::SameCopy(_), None) => {
                return Err(QueueReason::FolderGone);
            }
        };
        let equipped = equipped.map_err(|error| not_ready(&error))?;
        if let Some(error) = equipped.without_hooks {
            return Err(QueueReason::Hooks(error));
        }
        Ok(Ready {
            head: ade_git::stands_at(&equipped.slot.path),
            root: equipped.slot.path,
            slot: Some(equipped.slot.index),
            branch: equipped.slot.branch,
            setup: self.setup(),
            port: equipped.port.map(|lent| lent.first),
            base: equipped.base,
        })
    }

    fn setup(&self) -> Option<String> {
        let is_new = self.place == TaskPlace::NewCopy;
        let run = self.approvals.load_run(self.project);
        run.ok().flatten()?.setup.filter(|_| is_new)
    }

    fn is_the_main_folder(&self) -> Result<Ready, QueueReason> {
        let root = self.yard.root.clone();
        let brings = ade_git::untrusted_commands(&root);
        if !brings.is_empty() {
            return Err(not_ready(&GitError::Untrusted(brings)));
        }
        if let Some(hooks) = &self.yard.hooks {
            let installed = hooks.install(&root);
            let installed = installed.or_else(|error| match brings_them_along(hooks, &root) {
                true => Ok(()),
                false => Err(error),
            });
            installed.map_err(|error| QueueReason::Hooks(why_not(hooks, &root, &error)))?;
        }
        Ok(Ready {
            root,
            slot: None,
            branch: None,
            setup: None,
            port: None,
            base: Given::default(),
            head: None,
        })
    }

    fn is_the_folder_of(&self, before: &TaskSession) -> Result<Ready, QueueReason> {
        Ok(Ready {
            root: before.project_root.clone(),
            slot: None,
            branch: before.branch.clone(),
            setup: None,
            port: None,
            base: Given::default(),
            head: None,
        })
    }
}

impl Drive {
    pub(super) async fn begins(&mut self, id: QueueTaskId) {
        let session = self.variants.session_of(id).unwrap_or_default();
        let news = QueueNews::Begins(session);
        if self.moves(id, news).await.is_some() {
            self.prepares(id);
        }
    }

    pub(super) fn yard(&self, project: ProjectId) -> Option<Yard> {
        let ports: Arc<dyn Ports> = Arc::<Store>::clone(&self.desk.store);
        Some(Yard {
            root: self.roots.get(&project)?.clone(),
            home: self.outfit.as_ref()?.worktrees.clone(),
            limit: MOST_COPIES,
            hooks: Some(self.grounds.hooks.clone()),
            ports: Some(ports),
            bases: Some(self.bases_of(project)),
        })
    }

    pub(super) fn bases_of(&self, project: ProjectId) -> OwnBases {
        let approvals = self.grounds.approvals.clone();
        OwnBases::of(approvals, project, Arc::new(Docker::locate))
    }

    pub(super) async fn knows_the_bases(&mut self) {
        let sessions = self.sessions.values().filter(|it| it.slot.is_some());
        let copies = sessions.filter_map(|session| {
            let project = session.project_id?;
            let root = self.roots.get(&project)?.clone();
            Some((self.bases_of(project), root, session.project_root.clone()))
        });
        let copies: Vec<_> = copies.collect();
        let read = spawn_blocking(move || {
            let known = copies.into_iter().map(|(bases, root, copy)| {
                let given = bases.known_to(&root, &copy);
                (copy, given)
            });
            known.collect::<Vec<_>>()
        });
        let known = read.await.unwrap_or_else(|_| {
            tracing::error!("which bases the worktrees have is not known");
            Vec::new()
        });
        for (copy, given) in known {
            if given.lacks_a_base() {
                self.works_without_a_base(&copy);
            }
            if !given.env.is_empty() {
                self.copies.env.insert(copy, given.env);
            }
        }
    }

    fn works_without_a_base(&mut self, copy: &Path) {
        let is_there = |task: &&QueuedTask| {
            let session = task.session_id.and_then(|id| self.sessions.get(&id));
            !task.step.is_over() && session.is_some_and(|it| it.project_root == copy)
        };
        let there = self.tasks.iter().filter(is_there).map(|task| task.id);
        self.copies.without_a_base.extend(there);
    }

    pub(super) fn in_use(&self) -> Vec<String> {
        let sessions = self.sessions.values().filter(|session| session.is_active());
        let of_tasks = keep_their_copies(&self.tasks).into_iter();
        let seated = self.desk.seats.live().into_iter();
        let seated = seated.filter_map(|seat| seat.session());
        let all = sessions.map(|session| session.id).chain(of_tasks);
        let all = all.chain(seated).chain(self.variants.holds());
        all.map(|id| id.to_string()).collect()
    }

    fn earlier_in_the_copy_of(&self, task: &QueuedTask) -> Vec<(QueueTaskId, SessionId)> {
        let begun_by = |task: &QueuedTask| began_its_copy(task, &self.tasks).id;
        let own = begun_by(task);
        let over = self.tasks.iter().filter(|other| other.step.is_over());
        let there = over.filter(|other| other.id != task.id && begun_by(other) == own);
        there
            .filter_map(|other| Some((other.id, other.session_id?)))
            .collect()
    }

    pub(super) fn prepares(&mut self, id: QueueTaskId) {
        let Some(task) = self.task(id).cloned() else {
            return;
        };
        let earlier = self.earlier_in_the_copy_of(&task);
        let (Some(session), Some(yard)) = (task.session_id, self.yard(task.project_id)) else {
            let gone = Err(QueueReason::FolderGone);
            let _ = self.own.send(Word::Ready(id, gone));
            return;
        };
        let owner = match task.place {
            TaskPlace::SameCopy(owner) => self.task(owner).and_then(|owner| owner.session_id),
            TaskPlace::NewCopy | TaskPlace::Main => None,
        };
        let ground = Ground {
            yard,
            from: self.variants.base_of(id),
            approvals: self.grounds.approvals.clone(),
            project: task.project_id,
            session,
            task: task.text.clone(),
            place: task.place,
            before: owner.and_then(|id| self.sessions.get(&id).map(|it| TaskSession::clone(it))),
            earlier: earlier.iter().map(|(_, it)| it.to_string()).collect(),
            in_use: self.in_use(),
            issue: task.issue.clone(),
            data: self.grounds.data.clone(),
        };
        for (task, session) in earlier {
            self.ends_every_agent_of(task, session);
        }
        let own = self.own.clone();
        tokio::spawn(async move {
            let prepared = spawn_blocking(move || ground.is_prepared()).await;
            let broken = |error: tokio::task::JoinError| Err(QueueReason::Copy(error.to_string()));
            let _ = own.send(Word::Ready(id, prepared.unwrap_or_else(broken)));
        });
    }

    fn session_of(&self, task: &QueuedTask, id: SessionId, ready: &Ready) -> TaskSession {
        let phone = self.outfit.as_ref().map(|outfit| &outfit.phone);
        let on_the_phone = phone.and_then(|phone| phone.for_a_task(task.phone));
        let mut session = TaskSession::new("", "", &ready.root)
            .with_id(id)
            .with_project(task.project_id)
            .with_permission_mode(task.mode)
            .with_model(task.model.alias())
            .with_effort(task.effort)
            .wanting_the_phone(on_the_phone);
        session.waits_with(&task.text);
        session.strangers = task.issue.as_ref().and_then(|issue| issue.others());
        session.slot = ready.slot;
        session.branch.clone_from(&ready.branch);
        session.does(Told::RunningInTheTerminal);
        session
    }

    pub(super) async fn is_ready(&mut self, id: QueueTaskId, ready: Ready) {
        let Some(task) = self.task(id).cloned() else {
            return;
        };
        let was_begun = task.step == QueueStep::Starting;
        let is_awaited = was_begun || task.step == QueueStep::Preparing;
        let Some(session) = task.session_id.filter(|_| is_awaited) else {
            return;
        };
        if let Some(port) = ready.port {
            self.ports.insert(ready.root.clone(), port);
        }
        if ready.base.lacks_a_base() {
            let count = ready.base.troubles.len();
            tracing::warn!(count, "a worktree has no base of its own");
            self.copies.without_a_base.insert(id);
        }
        self.copies
            .env
            .insert(ready.root.clone(), ready.base.env.clone());
        if let Some(head) = ready.head.clone() {
            self.copies.heads.insert(id, head);
        }
        let session = Arc::new(self.session_of(&task, session, &ready));
        self.notes_that_the_phone_is_away(&task, session.id);
        self.desk
            .bus
            .publish(BusEvent::Session(Arc::clone(&session)));
        self.sessions.insert(session.id, Arc::clone(&session));
        self.links_the_issue(&task, session.id).await;
        match &ready.setup {
            _ if was_begun => self.starts(id, &session, None, Some(SendWhy::Task)),
            Some(line) => self.sets_up(id, &session, line),
            None => self.is_set_up(id, None).await,
        }
    }

    pub(super) async fn is_set_up(&mut self, id: QueueTaskId, failed: Option<String>) {
        let session = self.task(id).and_then(|task| task.session_id);
        let session = session.and_then(|id| self.sessions.get(&id).cloned());
        if let Some(last) = failed {
            self.live.remove(&id);
            self.moves(id, QueueNews::IsNotReady(QueueReason::Setup(last)))
                .await;
            return;
        }
        let moved = self.moves_with(id, QueueNews::IsReady, Some(RunWhy::First));
        match (moved.await, session) {
            (Some(moved), Some(session)) => self.starts(id, &session, None, moved.sends),
            _ => drop(self.live.remove(&id)),
        }
    }

    pub(super) async fn wears(&mut self, outfit: Outfit) {
        self.hears_from_a_window_of_the_lid(outfit.lid_closed);
        if self.outfit.as_ref() == Some(&outfit) {
            return;
        }
        let (file, written) = (self.grounds.outfit.clone(), serde_json::to_vec(&outfit));
        self.outfit = Some(outfit);
        let Ok(written) = written else {
            return;
        };
        let kept = spawn_blocking(move || {
            ade_core::disk::create_own_file(&file)?;
            std::fs::write(&file, &written)
        });
        let kept = kept.await;
        if let Ok(Err(error)) = kept {
            said(Err(error.to_string()));
        }
    }
}
