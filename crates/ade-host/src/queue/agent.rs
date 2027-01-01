use std::sync::Arc;

use ade_core::{
    AgentKind, AgentStatus, Cause, QueueNews, QueueReason, QueueStep, QueueTaskId, QueuedTask,
    RunWhy, SendWhy, SessionChange, SessionId, TaskCheck, TaskSession, TerminalId, Trouble, time,
};
use ade_project::{Check, Gates};
use ade_terminal::{Command, SpawnOptions};
use ade_words::Told;

use super::Word;
use super::drive::{Drive, Live};
use crate::exit::Exit;
use crate::launch::{From, Kit, SETUP_TAB};
use crate::own_words::{After, OwnWords};
use crate::seats::Seat;
use crate::wire::Spawn;

const LAST_LINES: usize = 12;

fn of_its_copy(
    mut options: SpawnOptions,
    session: &TaskSession,
    port: Option<u16>,
    base: &[(String, String)],
) -> SpawnOptions {
    for (name, value) in base {
        options = options.with_env(name, value);
    }
    for (name, value) in port.map(ade_git::port_env).into_iter().flatten() {
        options = options.with_env(name, value);
    }
    if let Some(home) = std::env::home_dir().filter(|_| session.slot.is_some()) {
        for (name, value) in ade_git::cache_env(&home) {
            options = options.with_env(name, value);
        }
    }
    options
}

pub(super) fn own_checks(asked: &TaskCheck) -> Option<Gates> {
    match asked {
        TaskCheck::Project => None,
        TaskCheck::Own(line) => Some(Gates::of([Check::new(line, line)])),
        TaskCheck::None => Some(Gates::default()),
    }
}

impl Drive {
    fn port_of(&self, session: &TaskSession) -> Option<u16> {
        self.ports.get(&session.project_root).copied()
    }

    fn base_of(&self, session: &TaskSession) -> &[(String, String)] {
        let own = self.copies.env.get(&session.project_root);
        own.map(Vec::as_slice).unwrap_or_default()
    }

    fn options(
        &self,
        kit: &Kit,
        session: &TaskSession,
        conversation: Option<&str>,
    ) -> SpawnOptions {
        let command = conversation.and_then(|known| kit.resumes(session, known));
        let command = command.unwrap_or_else(|| kit.starts(session));
        let options = SpawnOptions::new(command)
            .in_directory(&session.project_root)
            .with_env(ade_bridge::SESSION_VARIABLE, session.id.to_string())
            .with_env(ade_bridge::NO_SUGGESTIONS.0, ade_bridge::NO_SUGGESTIONS.1);
        let mut options = of_its_copy(
            options,
            session,
            self.port_of(session),
            self.base_of(session),
        );
        for (name, value) in &kit.pins {
            options = options.with_env(name, value);
        }
        options
    }

    fn is_checked_as_asked(&self, id: QueueTaskId, session: SessionId) {
        let checks = &self.grounds.checks;
        match self.task(id).map(|task| own_checks(&task.check)) {
            Some(Some(own)) => checks.are(session, own),
            Some(None) | None => checks.are_the_projects(session),
        }
    }

    pub(super) fn starts(
        &mut self,
        id: QueueTaskId,
        session: &TaskSession,
        conversation: Option<&str>,
        owes: Option<SendWhy>,
    ) {
        let Some(outfit) = &self.outfit else {
            return;
        };
        let kit = outfit.kit.for_the_queue(&self.grounds.hooks);
        let conversation = conversation.filter(|known| kit.resumes(session, known).is_some());
        let options = self.options(&kit, session, conversation);
        self.is_checked_as_asked(id, session.id);
        let terminal = TerminalId::new();
        let from = From::Agent(AgentKind::Claude, conversation.map(str::to_owned));
        let spawn = Spawn::of(terminal, Some(session.id), &options).about(from.about(&options));
        let tries = self.live.get(&id).map_or(0, |live| live.tries);
        let live = Live {
            owes,
            tries,
            knows_the_task: conversation.is_some(),
            ..Live::at(terminal, session.id)
        };
        self.live.insert(id, live);
        let own = self.own.clone();
        self.watches(&spawn, move |cause, _| {
            let _ = own.send(Word::Ended(id, terminal, cause));
        });
    }

    pub(super) fn starts_again(
        &mut self,
        id: QueueTaskId,
        session: SessionId,
        conversation: Option<&str>,
        owes: Option<SendWhy>,
    ) {
        self.comes_to_rest(session, Told::Resuming);
        if let Some(session) = self.sessions.get(&session).cloned() {
            self.starts(id, &session, conversation, owes);
        }
    }

    pub(super) fn comes_to_rest(&mut self, session: SessionId, note: Told) {
        let rest = SessionChange::Settled {
            status: AgentStatus::Idle,
            note: note.into(),
            trouble: None,
        };
        self.changes(session, &rest);
    }

    fn watches(&self, spawn: &Spawn, tell: impl FnOnce(Option<Cause>, String) + Send + 'static) {
        if let Err(error) = self.desk.seats.begins(spawn, None) {
            return tell(Some(crate::exit::not_opened(&error)), error);
        }
        self.awaits_the_end_of(spawn.terminal, tell);
    }

    pub(super) fn awaits_the_end_of(
        &self,
        terminal: TerminalId,
        tell: impl FnOnce(Option<Cause>, String) + Send + 'static,
    ) {
        let seats = Arc::clone(&self.desk.seats);
        let Some(seat) = seats.seat(terminal) else {
            return;
        };
        tokio::spawn(async move {
            let cause = seat.has_ended(&seats.changes).await;
            tell(cause, seat.last_lines(LAST_LINES));
        });
    }

    pub(super) fn sets_up(&mut self, id: QueueTaskId, session: &TaskSession, line: &str) {
        let Some(outfit) = &self.outfit else {
            return;
        };
        let command = Command::in_login_shell(outfit.kit.shell.as_str(), line);
        let options = SpawnOptions::new(command).in_directory(&session.project_root);
        let options = of_its_copy(
            options,
            session,
            self.port_of(session),
            self.base_of(session),
        );
        let about = From::Line(SETUP_TAB.to_owned()).about(&options);
        let terminal = TerminalId::new();
        let spawn = Spawn::of(terminal, Some(session.id), &options).about(about);
        self.live.insert(id, Live::at(terminal, session.id));
        let own = self.own.clone();
        self.watches(&spawn, move |cause, last| {
            let _ = own.send(Word::SetUp(id, cause.map(|_| last)));
        });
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
        let words = match (live.knows_the_task, why) {
            (true, SendWhy::Mend) => OwnWords::that_it_goes_on(After::AFall),
            (true, SendWhy::Reset) => OwnWords::that_it_goes_on(After::APause),
            _ => OwnWords::of_a_task(&task, &self.grounds.data),
        };
        let Some(send) = task.send(why, u32::from(live.tries) + 1, time::now()) else {
            return;
        };
        live.is_typing = true;
        let (desk, own, terminal) = (self.desk.clone(), self.own.clone(), live.terminal);
        tokio::spawn(async move {
            let how = desk.delivers(send, &words, terminal, &session).await;
            let _ = own.send(Word::Delivered(id, terminal, why, how));
        });
    }

    pub(super) fn ends_the_agent(&mut self, id: QueueTaskId) {
        let Some(live) = self.live.get_mut(&id) else {
            return;
        };
        live.is_let_go = true;
        self.desk.seats.ends(live.terminal);
    }

    pub(super) async fn starts_the_agent_anew(&mut self, id: QueueTaskId, owes: SendWhy) {
        self.ends_the_agent(id);
        let session = self.live.get(&id).map(|live| live.session);
        let Some(session) = session.and_then(|id| self.sessions.get(&id).cloned()) else {
            return;
        };
        let conversation = match self.task(id).cloned() {
            Some(task) => self.talk_that_knows(&task, &session).await,
            None => None,
        };
        self.starts_again(id, session.id, conversation.as_deref(), Some(owes));
    }

    pub(super) async fn gives_up_on_the_start(&mut self, id: QueueTaskId) {
        self.ends_the_agent(id);
        self.falls(id, Cause::NotStarted).await;
    }

    pub(super) async fn has_ended(
        &mut self,
        id: QueueTaskId,
        terminal: TerminalId,
        cause: Option<Cause>,
    ) {
        let is_this = |live: &&mut Live| live.terminal == terminal;
        let Some(live) = self.live.get_mut(&id).filter(is_this) else {
            return;
        };
        if live.is_typing {
            live.ended = Some(cause.unwrap_or(Cause::Crashed { code: 0 }));
            return;
        }
        let (session, is_let_go) = (live.session, live.is_let_go);
        if self.is_over(id) {
            self.live.remove(&id);
            let has_another = !self.desk.seats.agents_of(session).is_empty();
            let known = self.sessions.get(&session).filter(|_| !has_another);
            if known.is_some_and(|it| it.is_active()) {
                match cause {
                    Some(_) => self.changes(session, &SessionChange::LetGo),
                    None => self.settles(session, None),
                }
            }
            return;
        }
        if is_let_go {
            return;
        }
        if self.task(id).map(|task| task.step) == Some(QueueStep::Limited) {
            self.live.remove(&id);
            return;
        }
        self.falls(id, cause.unwrap_or(Cause::Crashed { code: 0 }))
            .await;
        if self.is_over(id) {
            self.live.remove(&id);
        }
    }

    fn is_over(&self, id: QueueTaskId) -> bool {
        self.task(id).is_none_or(|task| task.step.is_over())
    }

    pub(super) async fn falls(&mut self, id: QueueTaskId, cause: Cause) {
        let (is_gone, why) = (cause == Cause::ConversationGone, cause.clone());
        let session = self.live.get(&id).map(|live| live.session);
        let session = session.and_then(|id| self.sessions.get(&id).cloned());
        let was_interrupted = self.task(id).is_some_and(QueuedTask::was_interrupted);
        let run = (!was_interrupted).then_some(RunWhy::Mend);
        let moved = self.moves_with(id, QueueNews::Fell(cause), run).await;
        let (Some(moved), Some(session)) = (moved, session) else {
            return;
        };
        if moved.task.step == QueueStep::Starting {
            let owes = moved
                .sends
                .or(self.live.get(&id).and_then(|live| live.owes));
            let conversation = match is_gone {
                true => None,
                false => self.talk_that_knows(&moved.task, &session).await,
            };
            self.starts_again(id, session.id, conversation.as_deref(), owes);
        } else if moved.task.step.is_over() {
            self.settles(session.id, (!was_interrupted).then_some(why));
        }
    }

    pub(super) fn settles(&mut self, session: SessionId, fell: Option<Cause>) {
        let Some(known) = self.sessions.get(&session).cloned() else {
            return;
        };
        let (status, note) = match &fell {
            Some(cause) => (AgentStatus::Failed, cause.told()),
            None => (AgentStatus::Done, Told::EndedInUsta),
        };
        let was_active = known.is_active();
        let change = SessionChange::Settled {
            status,
            note: note.into(),
            trouble: fell.map(|cause| Trouble::new(cause).cutting_short(was_active)),
        };
        self.changes(session, &change);
    }

    fn begins_another_part(&mut self, id: QueueTaskId) {
        let Some(live) = self.live.get_mut(&id) else {
            return;
        };
        let session = self.sessions.get(&live.session);
        let spent = session.and_then(|session| session.spent.as_ref());
        live.spent_before = spent.map_or(0., |spent| spent.dollars);
        live.heard = None;
    }

    pub(super) async fn goes_on_after_a_limit(&mut self, id: QueueTaskId) {
        let live = self.live.get(&id);
        let seat = live.and_then(|live| self.desk.seats.seat(live.terminal));
        let agent_lives = seat.is_some_and(|seat| seat.is_live());
        if let Some(session) = self.task(id).and_then(|task| task.session_id) {
            self.grounds.halts.lets_go_on(session);
        }
        let session = live.map(|live| live.session).filter(|_| agent_lives);
        if let Some(session) = session {
            self.comes_to_rest(session, Told::Resuming);
        }
        let news = QueueNews::GoesOn { agent_lives };
        let was_a_fall = |task: &QueuedTask| matches!(task.reason, Some(QueueReason::Fault(_)));
        let run = match self.task(id).is_some_and(was_a_fall) {
            true => RunWhy::Mend,
            false => RunWhy::Reset,
        };
        let moved = self.moves_with(id, news, Some(run)).await;
        let Some(moved) = moved else {
            return;
        };
        if agent_lives {
            self.begins_another_part(id);
            return;
        }
        let session = moved.task.session_id;
        if let Some(session) = session.and_then(|id| self.sessions.get(&id).cloned()) {
            let conversation = self.talk_that_knows(&moved.task, &session).await;
            self.starts_again(id, session.id, conversation.as_deref(), moved.sends);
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
