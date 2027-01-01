use ade_core::forge::Kind;
use ade_core::{Lack, SessionId};
use ade_forge::Draft;
use gpui_kit::{AppContext as _, Context, Task};

use super::holds_a_key;
use crate::cockpit::Cockpit;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotWritten {
    HoldsAKey,
    NoWayIn,
    Unclear,
}

impl From<Lack> for NotWritten {
    fn from(lack: Lack) -> Self {
        match lack {
            Lack::NoProgram | Lack::NoSignIn | Lack::SignInExpired | Lack::TooOld(_) => {
                Self::NoWayIn
            }
            _ => Self::Unclear,
        }
    }
}

impl Cockpit {
    pub fn may_write_to_the_issue(&self, session: SessionId) -> bool {
        let is_told = self.forge.issues.told.contains(&session);
        self.issue_of(session).is_some() && !is_told
    }

    pub(crate) fn has_no_way_in(&self, session: SessionId, kind: Kind) -> bool {
        let lack = self.pr_of(session).and_then(|known| {
            let is_there = known.repo.kind == kind;
            known.lack.clone().filter(|_| is_there)
        });
        lack.is_some_and(|lack| NotWritten::from(lack) == NotWritten::NoWayIn)
    }

    pub(crate) fn writes_to_the_issue(
        &self,
        session: SessionId,
        text: String,
        cx: &Context<Self>,
    ) -> Task<Result<(), NotWritten>> {
        let root = self.state().session(session);
        let root = root.map(|known| known.project_root.clone());
        let link = self.issue_of(session).cloned();
        let (Some(doors), Some(link), Some(root)) = (self.doors(), link, root) else {
            return Task::ready(Err(NotWritten::NoWayIn));
        };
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
        cx.spawn(async move |this, cx| {
            let sent = sent.await;
            if sent.is_ok() {
                this.update(cx, |this, cx| {
                    this.forge.issues.told.insert(session);
                    cx.notify();
                })
                .ok();
            }
            sent
        })
    }
}
