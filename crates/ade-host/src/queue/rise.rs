use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    Cause, QueueNews, QueueSend, QueueStep, QueueTaskId, QueuedTask, RunWhy, SendState, SendWhy,
    SessionId, TaskSession, TerminalId, time,
};
use ade_project::Gates;
use ade_project::gates::{self, Report};
use ade_services::env_of_a_copy;
use ade_words::Told;
use chrono::{DateTime, TimeDelta, Utc};
use tokio::task::spawn_blocking;
use tokio::time::{Instant, Interval, interval_at};

use super::Word;
use super::agent::own_checks;
use super::drive::{Drive, Live, said};
use crate::own_words::{After, OwnWords};

const GOES_ON_ALONE_AFTER: TimeDelta = TimeDelta::minutes(10);
const SIGNS_EVERY: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rise {
    Stays,
    Prepares,
    StartsAnew,
    GoesOn(SendWhy),
    AsksTheTalk(SendWhy),
    WasCut,
    StandsBy,
    WaitsForItsReset,
    ChecksAgain,
}

pub(crate) fn waits_for_the_person(last_sign: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
    last_sign.is_none_or(|last| now - last >= GOES_ON_ALONE_AFTER)
}

pub(crate) fn signs_after_the_first() -> Interval {
    interval_at(Instant::now() + SIGNS_EVERY, SIGNS_EVERY)
}

pub(crate) fn rises(task: &QueuedTask, send: Option<&QueueSend>) -> Rise {
    let state = send.map(|send| send.state);
    let why = send.map_or(SendWhy::Task, |send| send.why);
    match task.step {
        QueueStep::Waiting => Rise::Stays,
        QueueStep::Preparing => Rise::Prepares,
        QueueStep::Starting => match state {
            Some(SendState::Typed) => Rise::AsksTheTalk(why),
            Some(SendState::Heard | SendState::ByClaude) => Rise::WasCut,
            Some(SendState::Planned | SendState::GaveUp) | None => match (task.started_at, why) {
                (None, _) => Rise::StartsAnew,
                (Some(_), SendWhy::Task) => Rise::GoesOn(SendWhy::Mend),
                (Some(_), why) => Rise::GoesOn(why),
            },
        },
        QueueStep::Asked if task.was_interrupted() => Rise::StandsBy,
        QueueStep::Working | QueueStep::Asked => Rise::WasCut,
        QueueStep::Limited => Rise::WaitsForItsReset,
        QueueStep::Checking => Rise::ChecksAgain,
        QueueStep::Done | QueueStep::Failed | QueueStep::Stopped | QueueStep::Skipped => {
            Rise::Stays
        }
    }
}

fn told_by(report: &Report) -> QueueNews {
    if report.passed() {
        return QueueNews::Passed {
            asks_in_words: false,
        };
    }
    let fell = report.failures();
    if report.for_agent().is_some() {
        let names: Vec<&str> = fell.map(|it| it.check.name.as_str()).collect();
        let names = names.join(", ");
        return QueueNews::DidNotPass(Told::ChecksFailed { names }.in_english());
    }
    let reasons = fell.map(|it| format!("{} {}", it.check.name, it.outcome.label()));
    let reasons = reasons.collect::<Vec<_>>().join("; ");
    QueueNews::ChecksDidNotRun(Told::ChecksCouldNotRun { reasons }.in_english())
}

async fn runs_again(shell: &str, folder: &Path, plan: &Gates) -> Report {
    let copy = folder.to_path_buf();
    let read = spawn_blocking(move || env_of_a_copy(&copy).map_err(|error| error.to_string()));
    let env = read.await.unwrap_or_else(|error| Err(error.to_string()));
    match env {
        Ok(env) => gates::run(shell, folder, &env, plan, |_| {}).await,
        Err(why) => Report::of_none_started(plan, &why),
    }
}

impl Drive {
    pub(super) async fn goes_on(&mut self, id: QueueTaskId, rise: Rise) {
        let Some(task) = self.task(id).cloned() else {
            return;
        };
        let session = task
            .session_id
            .and_then(|id| self.sessions.get(&id).cloned());
        match rise {
            Rise::Stays | Rise::WaitsForItsReset => {}
            Rise::Prepares => self.prepares(id),
            Rise::StartsAnew => match session {
                Some(session) => self.starts_again(id, session.id, None, Some(SendWhy::Task)),
                None => self.prepares(id),
            },
            Rise::GoesOn(why) => match session {
                Some(session) => self.goes_on_talking(id, &session, why).await,
                None => self.prepares(id),
            },
            Rise::AsksTheTalk(why) => self.asks_the_talk(id, &task, session, why).await,
            Rise::WasCut => self.was_cut(id, session).await,
            Rise::StandsBy => self.stands_by(id, session).await,
            Rise::ChecksAgain => self.checks_again(id, &task, session),
        }
    }

    fn checks_again(&self, id: QueueTaskId, task: &QueuedTask, session: Option<Arc<TaskSession>>) {
        let (Some(outfit), Some(session)) = (&self.outfit, session) else {
            let gone = QueueNews::ChecksDidNotRun(String::new());
            let _ = self.own.send(Word::News(id, gone));
            return;
        };
        let (approvals, project) = (self.grounds.approvals.clone(), task.project_id);
        let (own_checks, shell) = (own_checks(&task.check), outfit.kit.shell.clone());
        let own = self.own.clone();
        tokio::spawn(async move {
            let known = spawn_blocking(move || match own_checks {
                Some(own) => Some(own),
                None => approvals.load(project).ok().flatten(),
            });
            let plan = known.await.ok().flatten();
            let news = match plan.filter(|plan| !plan.checks.is_empty()) {
                Some(plan) => told_by(&runs_again(&shell, &session.project_root, &plan).await),
                None => QueueNews::ChecksDidNotRun(String::new()),
            };
            let _ = own.send(Word::News(id, news));
        });
    }

    async fn asks_the_talk(
        &mut self,
        id: QueueTaskId,
        task: &QueuedTask,
        session: Option<Arc<TaskSession>>,
        why: SendWhy,
    ) {
        let Some(session) = session else {
            return self.prepares(id);
        };
        let is_the_task = why == SendWhy::Task;
        let words = match why {
            SendWhy::Mend => OwnWords::that_it_goes_on(After::AFall),
            SendWhy::Reset => OwnWords::that_it_goes_on(After::APause),
            _ => OwnWords::of_a_task(task, &self.grounds.data),
        };
        let key = task.send_key(why).unwrap_or_default();
        let known = self.desk.asks(move |store| store.send(&key)).await;
        let typed = known.ok().flatten().and_then(|send| send.typed_at);
        let was_heard = match typed {
            Some(typed) => {
                self.desk.was_told(&session, words.text(), typed).await
                    || task.started_at.is_none() && self.heard_the_task(task, &session, typed).await
            }
            None => false,
        };
        if !was_heard && !is_the_task {
            return self.goes_on_talking(id, &session, why).await;
        }
        if !was_heard {
            return self.starts_again(id, session.id, None, Some(why));
        }
        if let Some(mut send) = task.send(why, 1, time::now()) {
            (send.state, send.typed_at, send.heard_at) = (SendState::Heard, typed, typed);
            said(self.desk.asks(move |store| store.keep_send(&send)).await);
        }
        self.moves(id, QueueNews::Heard).await;
        self.was_cut(id, Some(session)).await;
    }

    async fn goes_on_talking(&mut self, id: QueueTaskId, session: &TaskSession, why: SendWhy) {
        let Some(task) = self.task(id).cloned() else {
            return;
        };
        let conversation = self.talk_that_knows(&task, session).await;
        self.starts_again(id, session.id, conversation.as_deref(), Some(why));
    }

    fn goes_along_with(&mut self, id: QueueTaskId, terminal: TerminalId, session: SessionId) {
        let live = Live {
            knows_the_task: true,
            ..Live::at(terminal, session)
        };
        self.live.insert(id, live);
        let own = self.own.clone();
        self.awaits_the_end_of(terminal, move |cause, _| {
            let _ = own.send(Word::Ended(id, terminal, cause));
        });
    }

    async fn stands_by(&mut self, id: QueueTaskId, session: Option<Arc<TaskSession>>) {
        let still_waits = self.task(id).is_some_and(QueuedTask::was_interrupted);
        let Some(session) = session.filter(|_| still_waits) else {
            return;
        };
        if let Some(terminal) = self.agent_of(session.id) {
            self.goes_along_with(id, terminal, session.id);
        } else {
            self.moves_with(id, QueueNews::Interrupted, Some(RunWhy::Mend))
                .await;
            let conversation = session.agent_session.clone();
            self.starts_again(id, session.id, conversation.as_deref(), None);
        }
        let stopped_at = self.task(id).map(|task| task.changed_at);
        if let Some(live) = self.live.get_mut(&id) {
            live.heard = stopped_at;
        }
    }

    async fn was_cut(&mut self, id: QueueTaskId, session: Option<Arc<TaskSession>>) {
        let not_begun = self.task(id).filter(|task| task.started_at.is_none());
        if let Some((task, session)) = not_begun.cloned().zip(session.as_ref())
            && self.talk_that_knows(&task, session).await.is_some()
        {
            self.moves(id, QueueNews::Heard).await;
        }
        let news = QueueNews::Fell(Cause::Cut);
        let moved = self.moves_with(id, news, Some(RunWhy::Mend)).await;
        let Some(moved) = moved.filter(|moved| moved.task.step == QueueStep::Starting) else {
            return;
        };
        let Some(session) = session else {
            return self.prepares(id);
        };
        let conversation = self.talk_that_knows(&moved.task, &session).await;
        self.starts_again(id, session.id, conversation.as_deref(), moved.sends);
    }
}

#[cfg(test)]
mod tests {
    mod nights;

    use ade_core::{Base, Engine, ProjectId, QueueDraft, QueueReason};
    use ade_project::Check;
    use ade_project::gates::Outcome;
    use serde_json::json;

    use super::*;

    fn in_step(step: QueueStep) -> QueuedTask {
        let mut task = QueuedTask::new(QueueDraft::new(ProjectId::new(), "Fix"), 0, time::now());
        task.step = step;
        task
    }

    #[test]
    fn everything_unfinished_finds_its_way_back() {
        let found: Vec<Rise> = QueueStep::ALL
            .into_iter()
            .map(|step| rises(&in_step(step), None))
            .collect();
        assert_eq!(
            found,
            [
                Rise::Stays,
                Rise::Prepares,
                Rise::StartsAnew,
                Rise::WasCut,
                Rise::WasCut,
                Rise::WaitsForItsReset,
                Rise::ChecksAgain,
                Rise::Stays,
                Rise::Stays,
                Rise::Stays,
                Rise::Stays,
            ]
        );
    }

    #[test]
    fn nobody_goes_on_for_a_person_who_stopped_the_turn() {
        let mut task = in_step(QueueStep::Asked);
        task.started_at = Some(time::now());
        task.reason = Some(QueueReason::Person);
        assert_eq!(rises(&task, None), Rise::StandsBy);
        task.reason = Some(QueueReason::Question);
        assert_eq!(rises(&task, None), Rise::WasCut);
    }

    #[test]
    fn what_was_typed_decides_about_a_start_that_was_cut() {
        let task = in_step(QueueStep::Starting);
        let mut send = task.send(SendWhy::Task, 1, time::now()).unwrap();
        for (state, expected) in [
            (SendState::Planned, Rise::StartsAnew),
            (SendState::Typed, Rise::AsksTheTalk(SendWhy::Task)),
            (SendState::Heard, Rise::WasCut),
        ] {
            send.state = state;
            assert_eq!(rises(&task, Some(&send)), expected, "{state:?}");
        }
    }

    #[test]
    fn a_task_that_was_begun_goes_on_and_does_not_begin_again() {
        let mut task = in_step(QueueStep::Starting);
        task.started_at = Some(time::now());
        assert_eq!(rises(&task, None), Rise::GoesOn(SendWhy::Mend));
        for why in [SendWhy::Mend, SendWhy::Reset] {
            let mut send = task.send(why, 1, time::now()).unwrap();
            for (state, expected) in [
                (SendState::Planned, Rise::GoesOn(why)),
                (SendState::Typed, Rise::AsksTheTalk(why)),
                (SendState::Heard, Rise::WasCut),
            ] {
                send.state = state;
                assert_eq!(rises(&task, Some(&send)), expected, "{why:?} {state:?}");
            }
        }
    }

    #[test]
    fn after_ten_minutes_the_person_decides() {
        let now = time::now();
        let ago = |minutes| Some(now - TimeDelta::minutes(minutes));
        assert!(!waits_for_the_person(ago(9), now));
        assert!(waits_for_the_person(ago(10), now));
        assert!(waits_for_the_person(None, now));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_check_after_a_restart_goes_to_the_base_of_its_worktree() {
        let folder = tempfile::tempdir().unwrap();
        let (env, copy) = (folder.path().join(".env"), folder.path().join("slot-3"));
        std::fs::create_dir(&copy).unwrap();
        let common = "postgres://app@localhost/harbor_dev";
        std::fs::write(&env, format!("DATABASE_URL={common}\n")).unwrap();
        let base = Base::Server {
            engine: Engine::Postgres,
            service: "db".to_owned(),
            name: "harbor_dev".to_owned(),
            variables: vec!["DATABASE_URL".to_owned()],
        };
        let own = json!({ "base": base, "name": "harbor_dev_copy_3", "is_made": true });
        let record = json!({ "root": folder.path(), "branch": null, "bases": [own] });
        let kept = folder.path().join("slot-3.base.json");
        std::fs::write(kept, record.to_string()).unwrap();
        let plan = Gates::of([Check::new("base", "echo \"$DATABASE_URL\"")]);
        let report = runs_again("/bin/sh", &copy, &plan).await;
        assert_eq!(
            report.checked[0].output.trim(),
            format!("{common}_copy_3"),
            "never the common one"
        );
        std::fs::write(&env, "").unwrap();
        let report = runs_again("/bin/sh", &copy, &plan).await;
        let outcome = &report.checked[0].outcome;
        assert!(matches!(outcome, Outcome::Unstartable(_)), "{outcome:?}");
    }
}
