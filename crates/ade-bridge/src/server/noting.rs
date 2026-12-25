use ade_core::SessionId;

use super::Shared;
use crate::event::{HookEvent, HookKind};
use crate::loaded::LoadedRules;

impl Shared {
    pub(crate) fn noting(self, loaded: LoadedRules) -> Self {
        Self {
            loaded: Some(loaded),
            ..self
        }
    }

    pub(super) async fn has_noted(&self, session: SessionId, event: &HookEvent) -> bool {
        let HookKind::InstructionsLoaded(rule) = &event.kind else {
            return false;
        };
        if let Some(loaded) = &self.loaded {
            loaded.note(session, rule.clone()).await;
        }
        true
    }
}
