use std::sync::Arc;

use ade_core::{
    Cause, QueueNews, QueueStep, QueueTaskId, RunWhy, SendWhy, SessionId, TaskCheck, TaskSession,
    TerminalId, time,
};
use ade_project::{Check, Gates};
use ade_terminal::SpawnOptions;

use super::Word;
use super::drive::{Drive, Live};
use crate::exit::Exit;
use crate::launch::{Kit, about_an_agent};
use crate::seats::Seat;
use crate::wire::Spawn;

const GO_ON: &str = "continue";
const LAST_LINES: usize = 12;
const OWN_CHECK: &str = "The check of this task";

impl Drive {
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

    fn is_checked_as_asked(&self, id: QueueTaskId, session: SessionId) {
        let checks = &self.grounds.checks;
        match self.task(id).map(|task| &task.check) {
            Some(TaskCheck::Project) | None => checks.are_the_projects(session),
            Some(TaskCheck::Own(line)) => {
                checks.are(session, Gates::of([Check::new(OWN_CHECK, line)]))
            }
            Some(TaskCheck::None) => checks.are(session, Gates::default()),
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
        let Some(options) = Self::options(&outfit.kit, session, conversation) else {
            return;
        };
        self.is_checked_as_asked(id, session.id);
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
