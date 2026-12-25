use serde::{Deserialize, Serialize};

use crate::ids::SessionId;
use crate::phone::PhoneNews;
use crate::session::PermissionMode;
use crate::trace::{PermissionDecision, QuestionAnswer};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UserReply {
    Permission {
        session_id: SessionId,
        request_id: String,
        decision: PermissionDecision,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    Question {
        session_id: SessionId,
        request_id: String,
        answer: QuestionAnswer,
    },
    PermissionMode {
        session_id: SessionId,
        mode: PermissionMode,
    },
    AsksInTerminal {
        session_id: SessionId,
    },
    AnsweredInTerminal {
        session_id: SessionId,
    },
    Phone {
        session_id: SessionId,
        news: PhoneNews,
    },
}

impl UserReply {
    pub fn session_id(&self) -> SessionId {
        match self {
            UserReply::Permission { session_id, .. }
            | UserReply::Question { session_id, .. }
            | UserReply::PermissionMode { session_id, .. }
            | UserReply::Phone { session_id, .. }
            | UserReply::AsksInTerminal { session_id }
            | UserReply::AnsweredInTerminal { session_id } => *session_id,
        }
    }

    pub fn request_id(&self) -> Option<&str> {
        match self {
            UserReply::Permission { request_id, .. } | UserReply::Question { request_id, .. } => {
                Some(request_id)
            }
            UserReply::PermissionMode { .. }
            | UserReply::AsksInTerminal { .. }
            | UserReply::AnsweredInTerminal { .. }
            | UserReply::Phone { .. } => None,
        }
    }
}
