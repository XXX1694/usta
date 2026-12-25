use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{
    BusEvent, QueueNews, QueueReason, QueueStep, QueueTaskId, QueuedTask, RunWhy, SessionId,
    TaskPlace, TaskSession,
};
use ade_git::{GitError, Holders};
use ade_words::Told;
use tokio::task::spawn_blocking;

use super::Word;
use super::drive::{Drive, said};
use crate::copies::Yard;
use crate::wire::Outfit;

const COPIES: u8 = 12;

pub(crate) struct Ready {
    root: PathBuf,
    slot: Option<u8>,
    branch: Option<String>,
}

#[derive(Clone)]
struct Ground {
    yard: Yard,
    session: SessionId,
    place: TaskPlace,
    before: Option<TaskSession>,
    in_use: Vec<String>,
}

fn not_ready(error: &GitError) -> QueueReason {
    match error {
        GitError::PoolFull | GitError::PoolKeeps => QueueReason::NoSpace,
        other => QueueReason::Copy(other.to_string()),
    }
}

impl Ground {
    fn is_prepared(&self) -> Result<Ready, QueueReason> {
        let in_use = Holders::now(self.in_use.clone());
        let equipped = match (self.place, &self.before) {
            (TaskPlace::Main, _) => return self.is_the_main_folder(),
            (TaskPlace::NewCopy, _) => self.yard.prepares(self.session, ("", None), &in_use),
            (TaskPlace::SameCopy(_), Some(before)) => {
                let (Some(slot), Some(branch)) = (before.slot, before.branch.as_deref()) else {
                    return self.is_the_folder_of(before);
                };
                self.yard.reclaims(slot, &self.session.to_string(), branch)
            }
            (TaskPlace::SameCopy(_), None) => {
                return Err(QueueReason::Copy("the copy is gone".to_owned()));
            }
        };
        let equipped = equipped.map_err(|error| not_ready(&error))?;
        if let Some(error) = equipped.without_hooks {
            return Err(QueueReason::Hooks(error));
        }
        Ok(Ready {
            root: equipped.slot.path,
            slot: Some(equipped.slot.index),
            branch: equipped.slot.branch,
        })
    }

    fn is_the_main_folder(&self) -> Result<Ready, QueueReason> {
        let root = self.yard.root.clone();
        if let Some(hooks) = &self.yard.hooks {
            let installed = hooks.install(&root);
            installed.map_err(|error| QueueReason::Hooks(error.to_string()))?;
        }
        Ok(Ready {
            root,
            slot: None,
            branch: None,
        })
    }

    fn is_the_folder_of(&self, before: &TaskSession) -> Result<Ready, QueueReason> {
        Ok(Ready {
            root: before.project_root.clone(),
            slot: None,
            branch: before.branch.clone(),
        })
    }
}

impl Drive {
    pub(super) async fn begins(&mut self, id: QueueTaskId) {
        let news = QueueNews::Begins(SessionId::new());
        if self.moves(id, news).await.is_some() {
            self.prepares(id);
        }
    }

    fn in_use(&self) -> Vec<String> {
        let sessions = self.sessions.values().filter(|session| session.is_active());
        let of_tasks = self.tasks.iter().filter(|task| !task.step.is_over());
        let of_tasks = of_tasks.filter_map(|task| task.session_id);
        let all = sessions.map(|session| session.id).chain(of_tasks);
        all.map(|id| id.to_string()).collect()
    }

    fn prepares(&mut self, id: QueueTaskId) {
        let Some(task) = self.task(id) else {
            return;
        };
        let root = self.roots.get(&task.project_id);
        let (Some(session), Some(root), Some(outfit)) = (task.session_id, root, &self.outfit)
        else {
            let gone = QueueReason::Copy("the project is gone".to_owned());
            let _ = self.own.send(Word::Ready(id, Err(gone)));
            return;
        };
        let owner = match task.place {
            TaskPlace::SameCopy(owner) => self.task(owner).and_then(|owner| owner.session_id),
            TaskPlace::NewCopy | TaskPlace::Main => None,
        };
        let ground = Ground {
            yard: Yard {
                root: root.clone(),
                home: outfit.worktrees.clone(),
                limit: COPIES,
                hooks: Some(self.grounds.hooks.clone()),
            },
            session,
            place: task.place,
            before: owner.and_then(|id| self.sessions.get(&id).map(|it| TaskSession::clone(it))),
            in_use: self.in_use(),
        };
        let own = self.own.clone();
        tokio::spawn(async move {
            let prepared = spawn_blocking(move || ground.is_prepared()).await;
            let broken = |error: tokio::task::JoinError| Err(QueueReason::Copy(error.to_string()));
            let _ = own.send(Word::Ready(id, prepared.unwrap_or_else(broken)));
        });
    }

    fn session_of(task: &QueuedTask, id: SessionId, ready: &Ready) -> TaskSession {
        let mut session = TaskSession::new("", "", &ready.root)
            .with_id(id)
            .with_project(task.project_id)
            .with_permission_mode(task.mode)
            .with_model(task.model.alias())
            .with_effort(task.effort);
        session.waits_with(&task.text);
        session.slot = ready.slot;
        session.branch.clone_from(&ready.branch);
        session.does(Told::RunningInTheTerminal);
        session
    }

    pub(super) async fn is_ready(&mut self, id: QueueTaskId, ready: Ready) {
        let Some(task) = self.task(id).cloned() else {
            return;
        };
        let Some(session) = task
            .session_id
            .filter(|_| task.step == QueueStep::Preparing)
        else {
            return;
        };
        let session = Arc::new(Self::session_of(&task, session, &ready));
        self.desk
            .bus
            .publish(BusEvent::Session(Arc::clone(&session)));
        self.sessions.insert(session.id, Arc::clone(&session));
        let moved = self.moves_with(id, QueueNews::IsReady, Some(RunWhy::First));
        if let Some(moved) = moved.await {
            self.starts(id, &session, None, moved.sends);
        }
    }

    pub(super) async fn wears(&mut self, outfit: Outfit) {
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
