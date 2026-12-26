use ade_core::{QueueStep, QueueTaskId, SessionChange, SessionId, TerminalId};
use chrono::{DateTime, TimeDelta, Utc};

use super::drive::Drive;
use super::round::{goes_on_for_the_person, was_written_to_later};

const STAYS_FOR: TimeDelta = TimeDelta::seconds(60);

impl Drive {
    fn lets_go(&mut self, session: SessionId, terminal: TerminalId) {
        let agents = self.desk.seats.agents_of(session);
        if agents.iter().all(|other| *other == terminal) {
            self.changes(session, &SessionChange::LetGo);
        }
        self.desk.seats.ends(terminal);
    }

    pub(super) fn ends_every_agent_of(&mut self, id: QueueTaskId, session: SessionId) {
        self.changes(session, &SessionChange::LetGo);
        self.ends_the_agent(id);
        for terminal in self.desk.seats.agents_of(session) {
            self.desk.seats.ends(terminal);
        }
    }

    pub(super) fn is_ended_for_the_person(&mut self, id: QueueTaskId, session: SessionId) {
        let known = self.sessions.get(&session);
        if known.is_some_and(|it| it.is_active() || it.was_let_go()) {
            self.settles(session, None);
        }
        self.ends_every_agent_of(id, session);
    }

    pub(super) fn lets_go_of_who_ended(&mut self, now: DateTime<Utc>) {
        let mut ended = Vec::new();
        for (id, live) in &mut self.live {
            let task = self.tasks.iter().find(|task| task.id == *id);
            let session = self.sessions.get(&live.session);
            let ended_at = task.and_then(|task| task.ended_at);
            let rested_at = session.and_then(|session| session.rested_at);
            let since = ended_at.map(|ended| rested_at.map_or(ended, |rested| rested.max(ended)));
            let is_left_open = session.is_some_and(|it| it.is_active() && it.stopped_at.is_some());
            let both = task.zip(session);
            let is_written_to = both.is_some_and(|(task, it)| was_written_to_later(task, it));
            let is_answered = both.is_some_and(|(task, it)| goes_on_for_the_person(task, it));
            let is_stopped = task.is_none_or(|task| task.step == QueueStep::Stopped);
            let goes_at_once = is_stopped && !is_left_open && !is_written_to;
            let is_past = since.is_some_and(|since| goes_at_once || now - since > STAYS_FOR);
            let is_past = is_past && !is_answered;
            if (is_past || task.is_none()) && !live.is_let_go {
                live.is_let_go = true;
                ended.push((live.session, live.terminal));
            }
        }
        for (session, terminal) in ended {
            self.lets_go(session, terminal);
        }
    }
}
