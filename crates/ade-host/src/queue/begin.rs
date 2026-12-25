use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{
    BusEvent, Cause, QueueNews, QueueReason, QueueStep, QueueTaskId, QueuedTask, RunWhy, SendState,
    SendWhy, SessionId, TaskPlace, TaskSession, TerminalId, time,
};
use ade_git::{GitError, Holders};
use ade_terminal::SpawnOptions;
use ade_words::Told;
use tokio::task::spawn_blocking;

use super::Word;
use super::drive::{Drive, Live, said};
use super::rise::Rise;
use crate::copies::Yard;
use crate::exit::Exit;
use crate::launch::{Kit, about_an_agent};
use crate::seats::Seat;
use crate::wire::Spawn;

const COPIES: u8 = 12;
const GO_ON: &str = "continue";
const LAST_LINES: usize = 12;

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
        let (Some(session), Some(root)) = (task.session_id, self.roots.get(&task.project_id))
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
                home: self.grounds.worktrees.clone(),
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

    fn options(
        kit: &Kit,
        session: &TaskSession,
        conversation: Option<&str>,
    ) -> Option<SpawnOptions> {
        let command = match conversation {
            Some(conversation) => kit.resumes(session, conversation)?,
            None => kit.starts(session),
        };
        let mut options = SpawnOptions::new(command)
            .in_directory(&session.project_root)
            .with_env(ade_bridge::SESSION_VARIABLE, session.id.to_string());
        if let Some(home) = std::env::home_dir().filter(|_| session.slot.is_some()) {
            for (name, value) in ade_git::cache_env(&home) {
                options = options.with_env(name, value);
            }
        }
        for (name, value) in &kit.pins {
            options = options.with_env(name, value);
        }
        Some(options)
    }

    pub(super) fn starts(
        &mut self,
        id: QueueTaskId,
        session: &TaskSession,
        conversation: Option<&str>,
        owes: Option<SendWhy>,
    ) {
        let Some(kit) = &self.kit else {
            return;
        };
        let Some(options) = Self::options(kit, session, conversation) else {
            return;
        };
        let terminal = TerminalId::new();
        let about = about_an_agent(&options, conversation);
        let spawn = Spawn::of(terminal, Some(session.id), &options).about(about);
        let tries = self.live.get(&id).map_or(0, |live| live.tries);
        let live = Live {
            terminal,
            session: session.id,
            since: time::now(),
            owes,
            is_typing: false,
            tries,
            is_let_go: false,
        };
        self.live.insert(id, live);
        let own = self.own.clone();
        match self.desk.seats.begins(&spawn, None) {
            Ok(()) => {
                let seats = Arc::clone(&self.desk.seats);
                tokio::spawn(async move {
                    let Some(seat) = seats.seat(terminal) else {
                        return;
                    };
                    let cause = seat.has_ended(&seats.changes).await;
                    let _ = own.send(Word::Ended(id, terminal, cause));
                });
            }
            Err(error) => {
                let _ = own.send(Word::Ended(
                    id,
                    terminal,
                    Some(crate::exit::not_opened(&error)),
                ));
            }
        }
    }

    pub(super) fn types_for(&mut self, id: QueueTaskId) {
        let Some(task) = self.task(id).cloned() else {
            return;
        };
        let Some(live) = self.live.get_mut(&id).filter(|live| !live.is_typing) else {
            return;
        };
        let Some(session) = self.sessions.get(&live.session).cloned() else {
            return;
        };
        let has_come = session.heard_at.is_some_and(|heard| heard >= live.since);
        let Some(why) = live.owes.filter(|_| has_come && !task.step.is_over()) else {
            return;
        };
        if matches!(task.step, QueueStep::Asked | QueueStep::Limited) {
            return;
        }
        let words = match why {
            SendWhy::Reset => GO_ON.to_owned(),
            SendWhy::Mend if task.started_at.is_some() => GO_ON.to_owned(),
            _ => task.text.clone(),
        };
        let Some(send) = task.send(why, u32::from(live.tries) + 1, time::now()) else {
            return;
        };
        live.is_typing = true;
        let (desk, own, terminal) = (self.desk.clone(), self.own.clone(), live.terminal);
        tokio::spawn(async move {
            let how = desk.delivers(send, &words, terminal, &session).await;
            let _ = own.send(Word::Delivered(id, why, how));
        });
    }

    fn ends_the_agent(&mut self, id: QueueTaskId) {
        let Some(live) = self.live.get_mut(&id) else {
            return;
        };
        live.is_let_go = true;
        if let Some(seat) = self.desk.seats.seat(live.terminal) {
            tokio::spawn(crate::stop::end_one(seat));
        }
    }

    pub(super) async fn starts_the_agent_anew(&mut self, id: QueueTaskId, owes: SendWhy) {
        self.ends_the_agent(id);
        let session = self.live.get(&id).map(|live| live.session);
        let Some(session) = session.and_then(|id| self.sessions.get(&id).cloned()) else {
            return;
        };
        let has_begun = self.task(id).is_some_and(|task| task.started_at.is_some());
        let conversation = session.agent_session.clone().filter(|_| has_begun);
        self.starts(id, &session, conversation.as_deref(), Some(owes));
    }

    pub(super) async fn gives_up_on_the_start(&mut self, id: QueueTaskId) {
        self.ends_the_agent(id);
        self.moves(id, QueueNews::Fell(Cause::NotStarted)).await;
    }

    pub(super) async fn has_ended(
        &mut self,
        id: QueueTaskId,
        terminal: TerminalId,
        cause: Option<Cause>,
    ) {
        let is_this = |live: &&Live| live.terminal == terminal;
        let Some(live) = self.live.get(&id).filter(is_this) else {
            return;
        };
        if live.is_let_go {
            if self.task(id).is_none_or(|task| task.step.is_over()) {
                self.live.remove(&id);
            }
            return;
        }
        let cause = cause.unwrap_or(Cause::Crashed { code: 0 });
        let is_gone = cause == Cause::ConversationGone;
        let session = self.sessions.get(&live.session).cloned();
        let step = self.task(id).map(|task| task.step);
        if step == Some(QueueStep::Limited) || step == Some(QueueStep::Checking) {
            self.live.remove(&id);
            return;
        }
        let moved = self
            .moves_with(id, QueueNews::Fell(cause), Some(RunWhy::Mend))
            .await;
        let (Some(moved), Some(session)) = (moved, session) else {
            return;
        };
        if moved.task.step == QueueStep::Starting {
            let owes = moved
                .sends
                .or(self.live.get(&id).and_then(|live| live.owes));
            let conversation = session.agent_session.clone().filter(|_| !is_gone);
            let has_begun = moved.task.started_at.is_some();
            let conversation = conversation.filter(|_| has_begun);
            self.starts(id, &session, conversation.as_deref(), owes);
        }
    }

    pub(super) async fn goes_on_after_a_limit(&mut self, id: QueueTaskId) {
        let live = self.live.get(&id);
        let seat = live.and_then(|live| self.desk.seats.seat(live.terminal));
        let agent_lives = seat.is_some_and(|seat| seat.is_live());
        let news = QueueNews::GoesOn { agent_lives };
        let run = (!agent_lives).then_some(RunWhy::Reset);
        let Some(moved) = self.moves_with(id, news, run).await else {
            return;
        };
        if agent_lives {
            return;
        }
        let session = moved.task.session_id;
        if let Some(session) = session.and_then(|id| self.sessions.get(&id).cloned()) {
            let conversation = session.agent_session.clone();
            self.starts(id, &session, conversation.as_deref(), moved.sends);
        }
    }

    pub(super) async fn is_given(&mut self, kit: Kit) {
        if self.kit.as_ref() == Some(&kit) {
            return;
        }
        let (file, written) = (self.grounds.kit.clone(), serde_json::to_vec(&kit));
        self.kit = Some(kit);
        let Ok(written) = written else {
            return;
        };
        let kept = spawn_blocking(move || ade_core::disk::write_own_file(&file, &written)).await;
        if let Ok(Err(error)) = kept {
            said(Err(error.to_string()));
        }
    }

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
                Some(session) => self.starts(id, &session, None, Some(SendWhy::Task)),
                None => self.prepares(id),
            },
            Rise::AsksTheTalk => self.asks_the_talk(id, &task, session).await,
            Rise::WasCut => self.was_cut(id, session).await,
            Rise::ChecksAgain => {
                let told = "Usta was closed while the checks ran".to_owned();
                self.moves(id, QueueNews::ChecksDidNotRun(told)).await;
            }
        }
    }

    async fn asks_the_talk(
        &mut self,
        id: QueueTaskId,
        task: &QueuedTask,
        session: Option<Arc<TaskSession>>,
    ) {
        let Some(session) = session else {
            return self.prepares(id);
        };
        let key = task.send_key(SendWhy::Task).unwrap_or_default();
        let known = self.desk.asks(move |store| store.send(&key)).await;
        let typed = known.ok().flatten().and_then(|send| send.typed_at);
        let was_heard = match typed {
            Some(typed) => self.desk.was_told(&session, &task.text, typed).await,
            None => false,
        };
        if !was_heard {
            return self.starts(id, &session, None, Some(SendWhy::Task));
        }
        if let Some(mut send) = task.send(SendWhy::Task, 1, time::now()) {
            (send.state, send.typed_at, send.heard_at) = (SendState::Heard, typed, typed);
            said(self.desk.asks(move |store| store.keep_send(&send)).await);
        }
        self.moves(id, QueueNews::Heard).await;
        self.was_cut(id, Some(session)).await;
    }

    async fn was_cut(&mut self, id: QueueTaskId, session: Option<Arc<TaskSession>>) {
        let news = QueueNews::Fell(Cause::Cut);
        let moved = self.moves_with(id, news, Some(RunWhy::Mend)).await;
        let (Some(moved), Some(session)) = (moved, session) else {
            return;
        };
        if moved.task.step == QueueStep::Starting {
            let conversation = session.agent_session.clone();
            self.starts(id, &session, conversation.as_deref(), moved.sends);
        }
    }
}

impl Seat {
    pub(crate) async fn has_ended(&self, changes: &tokio::sync::Notify) -> Option<Cause> {
        loop {
            let changed = changes.notified();
            if let Some(end) = self.end() {
                let exit = Exit {
                    code: end.code,
                    signal: end.signal,
                    was_heard: true,
                    is_young: false,
                    greeting: None,
                    said: self.last_lines(LAST_LINES),
                };
                return exit.cause();
            }
            changed.await;
        }
    }
}
