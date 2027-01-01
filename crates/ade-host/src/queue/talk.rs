use ade_core::{QueueSend, QueuedTask, SendState, TaskSession};
use chrono::{DateTime, Utc};

use super::drive::{Drive, said};
use crate::own_words::OwnWords;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Knows {
    TheTask,
    Nothing,
    WhatTheTalkSays(DateTime<Utc>),
}

pub(crate) fn last_of<'a>(task: &QueuedTask, sends: &'a [QueueSend]) -> Option<&'a QueueSend> {
    let own = sends.iter().filter(|send| send.task_id == Some(task.id));
    own.max_by_key(|send| {
        send.typed_at
            .unwrap_or(send.planned_at)
            .max(send.planned_at)
    })
}

pub(crate) fn what_it_knows(task: &QueuedTask, sends: &[QueueSend]) -> Knows {
    let own = || sends.iter().filter(|send| send.task_id == Some(task.id));
    if task.started_at.is_some() || own().any(|send| send.state.is_settled()) {
        return Knows::TheTask;
    }
    let typed = own().filter(|send| send.state == SendState::Typed);
    let first = typed.filter_map(|send| send.typed_at).min();
    first.map_or(Knows::Nothing, Knows::WhatTheTalkSays)
}

impl Drive {
    pub(super) async fn heard_the_task(
        &self,
        task: &QueuedTask,
        session: &TaskSession,
        since: DateTime<Utc>,
    ) -> bool {
        let words = OwnWords::of_a_task(task, &self.grounds.data);
        self.desk.was_told(session, words.text(), since).await
    }

    pub(super) async fn talk_that_knows(
        &self,
        task: &QueuedTask,
        session: &TaskSession,
    ) -> Option<String> {
        let conversation = session.agent_session.clone()?;
        let sends = match task.started_at {
            Some(_) => Vec::new(),
            None => self
                .desk
                .asks(ade_core::Store::sends)
                .await
                .unwrap_or_else(|error| {
                    said(Err(error));
                    Vec::new()
                }),
        };
        let knows = match what_it_knows(task, &sends) {
            Knows::TheTask => true,
            Knows::Nothing => false,
            Knows::WhatTheTalkSays(since) => self.heard_the_task(task, session, since).await,
        };
        knows.then_some(conversation)
    }
}
