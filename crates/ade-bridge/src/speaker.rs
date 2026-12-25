use ade_core::{Can, SessionId};
use serde_json::Value;
use tokio::sync::oneshot;

use crate::event::{Common, HookEvent, HookKind, ToolCall};
use crate::server::{Incoming, Shared};
use crate::status::StatusLine;

#[derive(Clone)]
pub struct Speaker {
    shared: Shared,
    session: SessionId,
}

#[derive(Clone)]
pub struct Speakers(Shared);

impl Speakers {
    pub(crate) fn over(shared: Shared) -> Self {
        Self(shared)
    }

    pub fn of(&self, session: SessionId) -> Speaker {
        Speaker::of(self.0.clone(), session)
    }
}

impl Speaker {
    pub(crate) fn of(shared: Shared, session: SessionId) -> Self {
        Self { shared, session }
    }

    pub fn session(&self) -> SessionId {
        self.session
    }

    pub async fn tells(&self, common: Common, kind: HookKind) {
        let event = HookEvent::said(common, kind);
        self.shared.hears(self.session, event).await;
    }

    pub async fn asks(&self, common: Common, kind: HookKind) -> Option<Value> {
        let event = HookEvent::said(common, kind);
        let again = event.clone();
        self.shared
            .is_asked(self.session, None, event, || Some(again.clone()))
            .await
    }

    pub fn thinks(&self, thought: &str, text: &str) {
        self.shared.takes(Incoming::Thinks {
            session: self.session,
            thought: thought.to_owned(),
            text: text.to_owned(),
        });
    }

    pub async fn judges(&self, common: Common, call: ToolCall) -> Option<String> {
        let event = HookEvent::said(common, HookKind::PreToolUse(call));
        self.shared.judges(self.session, &event).await
    }

    pub fn gives(&self, what: String) {
        self.shared.gives(self.session, what);
    }

    pub fn takes_back(&self) {
        self.shared.takes_back(self.session);
    }

    pub fn did_unasked(&self, call: ToolCall) {
        let session = self.session;
        self.shared.takes(Incoming::Unasked { session, call });
    }

    pub fn can(&self, can: Can) {
        let session = self.session;
        let can = Box::new(can);
        self.shared.takes(Incoming::Can { session, can });
    }

    pub fn asked_oddly(&self, what: String) {
        let session = self.session;
        self.shared.takes(Incoming::AsksOddly { session, what });
    }

    pub fn stands(&self, status: StatusLine) {
        let (line, _) = oneshot::channel();
        self.shared.takes(Incoming::Status {
            session: self.session,
            status: Box::new(status),
            line,
        });
    }
}
