mod can;

use std::path::PathBuf;

use ade_words::Told;
use serde::{Deserialize, Serialize};

use crate::ids::SessionId;

pub use can::{Can, GuestCommand, Setting, SettingChoice, SettingKind};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guest {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    #[serde(default)]
    pub always_asks: bool,
    #[serde(default)]
    pub can: Can,
}

impl Guest {
    pub fn named(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            line: None,
            always_asks: false,
            can: Can::default(),
        }
    }

    #[must_use]
    pub fn run_by(mut self, line: impl Into<String>) -> Self {
        self.line = Some(line.into());
        self
    }

    #[must_use]
    pub fn always_asking(mut self, always_asks: bool) -> Self {
        self.always_asks = always_asks;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestStart {
    pub guest: Guest,
    pub folder: PathBuf,
    pub shell: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub env: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "does", content = "with", rename_all = "snake_case")]
pub enum GuestWish {
    Begin(Box<GuestStart>),
    Say {
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pictures: Vec<PathBuf>,
    },
    Stop,
    Close,
    Choose {
        setting: Option<String>,
        value: String,
    },
}

impl GuestWish {
    pub fn say(text: impl Into<String>) -> Self {
        Self::Say {
            text: text.into(),
            pictures: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestAsk {
    pub session: SessionId,
    pub wish: GuestWish,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuestTrouble {
    Program,
    SignIn,
    Access,
    Trust,
    Update,
    Node,
    Protocol(u64),
    Acp,
    NotStarted,
    Closed { code: Option<i32> },
    Deaf,
}

impl GuestTrouble {
    pub fn told(&self) -> Told {
        match self {
            GuestTrouble::Program => Told::AgentNotInstalled,
            GuestTrouble::SignIn => Told::SignedOut,
            GuestTrouble::Access => Told::AccountNotAllowed,
            GuestTrouble::Trust => Told::FolderNotTrusted,
            GuestTrouble::Update => Told::AgentTooOld,
            GuestTrouble::Node => Told::AgentNeedsNode,
            GuestTrouble::Protocol(_) => Told::AgentSpeaksAnotherVersion,
            GuestTrouble::Acp => Told::ProgramDoesNotSpeakAcp,
            GuestTrouble::NotStarted => Told::AgentDidNotStart,
            GuestTrouble::Closed { .. } => Told::AgentClosedByItself,
            GuestTrouble::Deaf => Told::AgentDidNotListen,
        }
    }
}
