use ade_core::SessionId;
use serde_json::Value;
use tokio::sync::oneshot;

use crate::event::{Common, HookEvent, HookKind};
use crate::server::{Incoming, Shared};
use crate::status::StatusLine;

#[derive(Clone)]
pub struct Speaker {
    shared: Shared,
    session: SessionId,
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

    pub fn stands(&self, status: StatusLine) {
        let (line, _) = oneshot::channel();
        self.shared.takes(Incoming::Status {
            session: self.session,
            status: Box::new(status),
            line,
        });
    }
}
