use std::collections::HashMap;
use std::time::Duration;

use ade_core::{AgentKind, Cause, SessionId, TaskSession, UserReply, time};
use chrono::{DateTime, Utc};
use gpui_kit::{App, Context, SharedString, Task};

use super::{Change, Cockpit, SendBlock, nothing_was_said};

const ANSWER_DUE: Duration = Duration::from_secs(6);
const NEVER_ANNOUNCED: [char; 3] = ['/', '!', '#'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Start,
    Setup,
    Return,
    Question,
    Look,
    SignIn,
    Reset,
    Answer,
}

pub(crate) fn is_announced(text: &str) -> bool {
    !text.starts_with(NEVER_ANNOUNCED)
}

impl Wait {
    pub fn is_firm(self) -> bool {
        matches!(
            self,
            Wait::Start | Wait::Return | Wait::Question | Wait::Look
        )
    }
}

pub(super) struct Sent {
    text: String,
    at: DateTime<Utc>,
    is_late: bool,
    is_seen: bool,
    _clock: Task<()>,
}

fn is_answered(session: &TaskSession, sent: &Sent) -> bool {
    session.agent_status.is_ended()
        || session.main_agent_works()
        || session.turn_started_at.is_some_and(|turn| turn >= sent.at)
}

pub(super) type SaidBack = HashMap<(SessionId, String), SharedString>;

impl Cockpit {
    fn keeps_what_was_said(&self, reply: &UserReply) {
        let UserReply::Permission {
            session_id,
            request_id,
            reason,
            ..
        } = reply
        else {
            return;
        };
        let request = (*session_id, request_id.clone());
        let mut said = self.links.said_back.borrow_mut();
        match reason.as_deref().map(str::trim) {
            Some(words) if !words.is_empty() => said.insert(request, words.to_owned().into()),
            _ => said.remove(&request),
        };
    }

    pub(super) fn forgets_what_was_said(&self, id: SessionId) {
        let mut said = self.links.said_back.borrow_mut();
        said.retain(|(session, _), _| *session != id);
    }

    pub(crate) fn said_back(&self, session: SessionId, request: &str) -> Option<SharedString> {
        let said = self.links.said_back.borrow();
        said.get(&(session, request.to_owned())).cloned()
    }

    pub fn reply(&self, reply: UserReply) -> bool {
        match &self.bus {
            Some(bus) => {
                self.notes_the_answer(&reply);
                self.keeps_what_was_said(&reply);
                bus.publish_reply(reply);
                true
            }
            None => false,
        }
    }

    pub(super) fn expect_an_answer(&mut self, id: SessionId, text: &str, cx: &mut Context<Self>) {
        let is_told = self.state.session(id).is_some_and(|session| {
            session.agent == AgentKind::Claude && !session.main_agent_works() && is_announced(text)
        });
        if !is_told {
            return;
        }
        let clock = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWER_DUE).await;
            this.update(cx, |this, cx| {
                if let Some(sent) = this.links.sent.get_mut(&id) {
                    sent.is_late = true;
                    cx.notify();
                }
            })
            .ok();
        });
        let sent = Sent {
            text: text.to_owned(),
            at: time::now(),
            is_late: false,
            is_seen: false,
            _clock: clock,
        };
        self.links.sent.insert(id, sent);
    }

    pub(super) fn hear_answers(&mut self, changes: &[Change]) {
        for change in changes {
            let Change::Session(id) = change else {
                continue;
            };
            let answered = self
                .links
                .sent
                .get(id)
                .zip(self.state.session(*id))
                .is_some_and(|(sent, session)| is_answered(session, sent));
            if answered {
                self.links.sent.remove(id);
            }
        }
    }

    pub fn unanswered(&self, id: SessionId) -> Option<&str> {
        let sent = self.links.sent.get(&id).filter(|sent| sent.is_late)?;
        Some(&sent.text)
    }

    pub(super) fn lies_unseen(&self, id: SessionId) -> bool {
        self.links
            .sent
            .get(&id)
            .is_some_and(|sent| sent.is_late && !sent.is_seen)
    }

    pub fn can_send_again(&self, id: SessionId) -> bool {
        self.unanswered(id).is_some() && !self.lies_unseen(id)
    }

    pub(super) fn note_the_looks(&mut self, cx: &mut Context<Self>) {
        let seen: Vec<SessionId> = self
            .links
            .sent
            .iter()
            .filter(|(id, sent)| sent.is_late && !sent.is_seen && self.sees_the_agent(**id, cx))
            .map(|(id, _)| *id)
            .collect();
        for id in seen {
            if let Some(sent) = self.links.sent.get_mut(&id) {
                sent.is_seen = true;
                cx.notify();
            }
        }
    }

    pub fn is_being_heard(&self, id: SessionId) -> bool {
        self.links.sent.get(&id).is_some_and(|sent| !sent.is_late)
    }

    pub fn send_again(&mut self, id: SessionId, cx: &mut Context<Self>) -> bool {
        if !self.can_send_again(id) {
            return false;
        }
        let Some(sent) = self.links.sent.remove(&id) else {
            return false;
        };
        let text = sent.text.clone();
        let is_sent = self.send_prompt_to(id, &text, cx);
        if !is_sent {
            self.links.sent.insert(id, sent);
        }
        is_sent
    }

    pub fn waits_for(&self, id: SessionId, cx: &App) -> Option<Wait> {
        let session = self.state.session(id)?;
        match self.send_block_for(id, cx) {
            Some(SendBlock::NotHeard) => return Some(Wait::Start),
            Some(SendBlock::NotRunning) => {
                let begins_anew =
                    nothing_was_said(session) && self.can_return_to_its_worktree(session);
                let runs_again = begins_anew || self.can_resume(id, cx);
                return runs_again.then_some(Wait::Return);
            }
            Some(SendBlock::Asks) if self.lies_unseen(id) => return Some(Wait::Look),
            Some(SendBlock::Asks) => return Some(Wait::Question),
            Some(SendBlock::CardOpen) | None => {}
        }
        if self.waits_for_its_setup(id) {
            return Some(Wait::Setup);
        }
        if self.is_signed_out(session) {
            return Some(Wait::SignIn);
        }
        if self.unanswered(id).is_some() {
            return Some(Wait::Answer);
        }
        let trouble = session.trouble.as_ref()?;
        let limited =
            matches!(trouble.cause, Cause::Limit(_)) && trouble.left(time::now()).is_some();
        limited.then_some(Wait::Reset)
    }
}
