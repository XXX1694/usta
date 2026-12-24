use std::sync::Arc;

use ade_core::{EventId, SessionId};

use crate::event::{HookEvent, HookKind};
use crate::tools::as_tool_use;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AskId {
    Named { name: Arc<str>, about: Arc<str> },
    Nameless(u64),
}

fn wanted_by(event: &HookEvent) -> String {
    match &event.kind {
        HookKind::PermissionRequest {
            tool_name,
            tool_input,
            ..
        } => format!("{tool_name} {tool_input}"),
        HookKind::Stop {
            last_assistant_message,
            ..
        } => last_assistant_message.clone().unwrap_or_default(),
        _ => String::new(),
    }
}

impl AskId {
    pub(crate) fn given(name: Option<&str>, number: u64, event: &HookEvent) -> Self {
        match name.and_then(as_tool_use) {
            Some(name) => Self::Named {
                name: Arc::from(name),
                about: Arc::from(wanted_by(event)),
            },
            None => Self::Nameless(number),
        }
    }

    pub(crate) fn card(&self, session: SessionId, kind: &str) -> (String, EventId) {
        match self {
            Self::Named { name, about } => {
                let row = EventId::derived(session, &format!("{kind} {name} {about}"));
                (format!("{kind}-{row}"), row)
            }
            Self::Nameless(number) => (format!("{kind}-{number}"), EventId::new()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Visit {
    pub(crate) ask: AskId,
    pub(crate) number: u64,
}

impl Visit {
    pub(crate) fn is_about(&self, other: &Self) -> bool {
        self.ask == other.ask
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn wants(command: &str) -> HookEvent {
        HookEvent::parse(json!({
            "hook_event_name": "PermissionRequest",
            "tool_name": "Bash",
            "tool_input": { "command": command },
        }))
        .unwrap()
    }

    #[test]
    fn an_ask_brought_again_has_the_same_card_and_another_wish_never() {
        let session = SessionId::new();
        let (make, remove) = (wants("make"), wants("rm -r build"));
        let named = AskId::given(Some("4F0C-aa_1"), 7, &make);
        let again = AskId::given(Some("4F0C-aa_1"), 8, &make);
        assert_eq!(named, again);
        let card = |ask: &AskId| ask.card(session, "permission");
        assert_eq!(card(&named), card(&again));

        let other = AskId::given(Some("4F0C-aa_1"), 9, &remove);
        assert_ne!(named, other);
        assert_ne!(card(&named).0, card(&other).0);
        assert_ne!(card(&named).1, card(&other).1);
        for odd in [None, Some(""), Some("a b"), Some("../x")] {
            let nameless = AskId::given(odd, 7, &make);
            assert_eq!(card(&nameless).0, "permission-7");
            assert_ne!(card(&nameless).1, card(&nameless).1);
        }
    }
}
