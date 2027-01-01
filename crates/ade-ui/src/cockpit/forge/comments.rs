use ade_core::forge::{IssueLink, Kind};
use ade_core::{Lack, SessionId, time};
use ade_forge::Draft;
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Task};
use tokio::sync::oneshot;

use super::holds_a_key;
use crate::cockpit::Cockpit;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotWritten {
    HoldsAKey,
    NoWayIn,
    Refused(String),
    Offline,
    Limited,
    Unclear(String),
}

impl From<Lack> for NotWritten {
    fn from(lack: Lack) -> Self {
        match lack {
            Lack::NoProgram | Lack::NoSignIn | Lack::SignInExpired | Lack::TooOld(_) => {
                Self::NoWayIn
            }
            Lack::NotAllowed(words) if !words.is_empty() => Self::Refused(words),
            Lack::Offline => Self::Offline,
            Lack::Limited { .. } => Self::Limited,
            Lack::Said(words) => Self::Unclear(words),
            _ => Self::Unclear(String::new()),
        }
    }
}

impl Cockpit {
    pub fn may_write_to_the_issue(&self, session: SessionId) -> bool {
        self.issue_of(session).is_some() && !self.is_writing_to_the_issue(session)
    }

    pub fn is_writing_to_the_issue(&self, session: SessionId) -> bool {
        self.forge.issues.writing.contains(&session)
    }

    pub fn wrote_to_the_issue_at(&self, session: SessionId) -> Option<DateTime<Utc>> {
        self.issue_of(session)?.told_at
    }

    pub(crate) fn has_no_way_in(&self, session: SessionId, kind: Kind) -> bool {
        let lack = self.pr_of(session).and_then(|known| {
            let is_there = known.repo.kind == kind;
            known.lack.clone().filter(|_| is_there)
        });
        lack.is_some_and(|lack| NotWritten::from(lack) == NotWritten::NoWayIn)
    }

    pub(crate) fn writes_to_the_issue(
        &mut self,
        session: SessionId,
        text: String,
        cx: &mut Context<Self>,
    ) -> Option<Task<Result<(), NotWritten>>> {
        if self.is_writing_to_the_issue(session) {
            return None;
        }
        let root = self.state().session(session);
        let root = root.map(|known| known.project_root.clone());
        let link = self.issue_of(session).cloned();
        let (Some(doors), Some(link), Some(root)) = (self.doors(), link, root) else {
            return Some(Task::ready(Err(NotWritten::NoWayIn)));
        };
        self.forge.issues.writing.insert(session);
        let sent = cx.background_spawn(async move {
            let secrets = ade_git::secrets_of(&root);
            let said = Draft {
                body: text,
                ..Draft::default()
            };
            if holds_a_key(&said, &secrets) {
                return Err(NotWritten::HoldsAKey);
            }
            let door = doors.door(link.id.repo.kind)?;
            door.comment(&link.id.repo, link.id.number, &said.body)?;
            Ok(())
        });
        let (tells, told) = oneshot::channel();
        cx.spawn(async move |this, cx| {
            let sent = sent.await;
            let went = sent.is_ok();
            this.update(cx, |this, cx| this.has_written(session, went, cx))
                .ok();
            tells.send(sent).ok();
        })
        .detach();
        let unheard = || Err(NotWritten::Unclear(String::new()));
        Some(cx.background_spawn(async move { told.await.unwrap_or_else(|_| unheard()) }))
    }

    fn has_written(&mut self, session: SessionId, went: bool, cx: &mut Context<Self>) {
        self.forge.issues.writing.remove(&session);
        if let Some(link) = self.issue_of(session).cloned().filter(|_| went) {
            let told_at = Some(time::now());
            self.links_an_issue(session, IssueLink { told_at, ..link }, cx);
        }
        cx.notify();
    }
}
