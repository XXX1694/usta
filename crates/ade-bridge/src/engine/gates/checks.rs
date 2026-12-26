use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ade_core::{ProjectId, SessionId};
use ade_project::gates::{self, FilesState, Report};
use ade_project::{Approvals, Gates};
use ade_services::{Env, env_of_a_copy};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::{JoinHandle, JoinSet};

use super::super::brief::may_be_read;
use super::super::keeper::Told;
use super::{GateMemory, Passed, Step};
use crate::server::Incoming;
use crate::visit::Visit;

const ANSWERED_ELSEWHERE_WITHIN: Duration = Duration::from_secs(1);

type Chosen = Arc<Mutex<HashMap<SessionId, Gates>>>;

async fn files_of(folder: &Path) -> Option<FilesState> {
    match may_be_read(folder).await {
        true => FilesState::of(folder).await,
        false => None,
    }
}

async fn env_of(folder: &Path) -> Result<Env, String> {
    let copy = folder.to_path_buf();
    let read = tokio::task::spawn_blocking(move || env_of_a_copy(&copy));
    let read = read.await.map_err(|error| error.to_string())?;
    read.map_err(|error| error.to_string())
}

#[derive(Clone)]
pub(crate) struct Checks {
    approvals: Approvals,
    shell: String,
    own: UnboundedSender<Incoming>,
    chosen: Chosen,
}

impl Checks {
    pub(crate) fn of(approvals: Approvals, shell: &str, own: UnboundedSender<Incoming>) -> Self {
        Self {
            approvals,
            shell: shell.to_owned(),
            own,
            chosen: Chosen::default(),
        }
    }

    pub(crate) fn chosen(&self) -> MutexGuard<'_, HashMap<SessionId, Gates>> {
        self.chosen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(in crate::engine) async fn approved(&self, project: ProjectId) -> Option<Gates> {
        let approvals = self.approvals.clone();
        let loaded = tokio::task::spawn_blocking(move || approvals.load(project));
        loaded.await.ok()?.ok()?
    }

    pub(in crate::engine) fn tell_of_files(&self, session: SessionId, told: Told) {
        let _ = self.own.send(Incoming::Files { session, told });
    }

    pub(in crate::engine) fn look_again(&self, session: SessionId, visit: Visit) {
        let own = self.own.clone();
        tokio::spawn(async move {
            tokio::time::sleep(ANSWERED_ELSEWHERE_WITHIN).await;
            let _ = own.send(Incoming::Abandoned {
                session,
                visit,
                expired: true,
            });
        });
    }

    pub(super) fn start(
        &self,
        session: SessionId,
        run: u64,
        project: ProjectId,
        folder: PathBuf,
        memory: GateMemory,
    ) -> JoinHandle<()> {
        let Checks {
            approvals,
            shell,
            own,
            ..
        } = self.clone();
        let chosen = self.chosen().get(&session).cloned();
        self.watch(session, run, async move {
            let tell = |step: Step| {
                let _ = own.send(Incoming::Checked { session, run, step });
            };
            let approved = match chosen {
                Some(chosen) => Ok(Ok(Some(chosen))),
                None => tokio::task::spawn_blocking(move || approvals.load(project)).await,
            };
            let plan = match approved {
                Ok(Ok(Some(plan))) if !plan.checks.is_empty() => plan,
                Ok(Err(error)) => {
                    tracing::warn!(%error, "the approved checks cannot be read");
                    return tell(Step::Nothing);
                }
                _ => return tell(Step::Nothing),
            };
            let before = files_of(&folder).await;
            let known = before.map(|files| Passed {
                plan: plan.clone(),
                files,
            });
            if known.is_some() && known == memory.passed {
                return tell(Step::Unchanged(plan));
            }
            let ordered = plan.starting_with(&memory.failed);
            let report = match env_of(&folder).await {
                Ok(env) => {
                    let told = |progress| tell(Step::Progress(progress));
                    gates::run(&shell, &folder, &env, &ordered, told).await
                }
                Err(why) => Report::of_none_started(&ordered, &why),
            };
            let is_still = report.passed() && files_of(&folder).await == before;
            let logs = memory.logs;
            let written = tokio::task::spawn_blocking(move || {
                let told = report.for_agent_keeping(logs.as_deref());
                (report, told)
            });
            let Ok((report, told)) = written.await else {
                return tell(Step::Nothing);
            };
            tell(Step::Done {
                report,
                told,
                passed: known.filter(|_| is_still),
                retries: plan.retries,
            });
        })
    }

    fn watch(
        &self,
        session: SessionId,
        run: u64,
        checking: impl Future<Output = ()> + Send + 'static,
    ) -> JoinHandle<()> {
        let own = self.own.clone();
        tokio::spawn(async move {
            let mut running = JoinSet::new();
            running.spawn(checking);
            if let Some(Err(error)) = running.join_next().await {
                tracing::error!(%error, "the checks stopped halfway");
                let step = Step::Nothing;
                let _ = own.send(Incoming::Checked { session, run, step });
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::sync::mpsc::unbounded_channel;

    use super::*;

    fn checks() -> (Checks, tokio::sync::mpsc::UnboundedReceiver<Incoming>) {
        let (own, told) = unbounded_channel();
        let approvals = Approvals::at(std::path::Path::new("/nowhere"));
        let checks = Checks::of(approvals, "/bin/sh", own);
        (checks, told)
    }

    #[tokio::test]
    async fn checks_that_panic_let_the_turn_end() {
        let (checks, mut told) = checks();
        let session = SessionId::new();
        let _run = checks.watch(session, 7, async { panic!("a test dropped the checks") });
        let told = tokio::time::timeout(Duration::from_secs(5), told.recv()).await;
        assert!(matches!(
            told.unwrap(),
            Some(Incoming::Checked {
                run: 7,
                step: Step::Nothing,
                ..
            })
        ));
    }

    #[tokio::test]
    async fn checks_that_are_called_off_stop_and_say_nothing() {
        let (checks, mut told) = checks();
        let (alive, mut is_gone) = tokio::sync::oneshot::channel::<()>();
        let run = checks.watch(SessionId::new(), 7, async move {
            let _alive = alive;
            std::future::pending().await
        });
        tokio::task::yield_now().await;
        run.abort();
        let gone = tokio::time::timeout(Duration::from_secs(5), &mut is_gone).await;
        assert!(gone.unwrap().is_err(), "what ran is dropped");
        assert!(told.try_recv().is_err());
    }
}
