use std::fmt;
use std::sync::Arc;

use ade_core::{EventId, SessionId};

use crate::tools::as_tool_use;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AskId {
    Named(Arc<str>),
    Nameless(u64),
}

impl AskId {
    pub(crate) fn given(name: Option<&str>, number: u64) -> Self {
        match name.and_then(as_tool_use) {
            Some(name) => Self::Named(Arc::from(name)),
            None => Self::Nameless(number),
        }
    }

    pub(crate) fn row_of(&self, session: SessionId, request_id: &str) -> EventId {
        match self {
            Self::Named(_) => EventId::derived(session, request_id),
            Self::Nameless(_) => EventId::new(),
        }
    }
}

impl fmt::Display for AskId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Named(name) => formatter.write_str(name),
            Self::Nameless(number) => number.fmt(formatter),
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
    use super::*;

    #[test]
    fn an_ask_brought_again_has_the_same_row_and_a_nameless_one_never() {
        let session = SessionId::new();
        let row = |ask: &AskId| ask.row_of(session, &format!("permission-{ask}"));
        let named = AskId::given(Some("4F0C-aa_1"), 7);
        assert_eq!(named.to_string(), "4F0C-aa_1");
        assert_eq!(row(&named), row(&AskId::given(Some("4F0C-aa_1"), 8)));
        for odd in [None, Some(""), Some("a b"), Some("../x")] {
            let nameless = AskId::given(odd, 7);
            assert_eq!(nameless.to_string(), "7");
            assert_ne!(row(&nameless), row(&nameless));
        }
    }
}
