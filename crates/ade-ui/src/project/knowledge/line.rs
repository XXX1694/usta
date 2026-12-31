use std::path::PathBuf;

use ade_project::knowledge::Owner;
use ade_project::{KitKind, MadeIn};
use ade_words as say;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fold {
    Memory,
    Skills,
    Agents,
    Servers,
    Usta,
    Decisions,
    Hooks,
}

impl Fold {
    pub fn id(self) -> &'static str {
        match self {
            Fold::Memory => "memory",
            Fold::Skills => "skills",
            Fold::Agents => "agents",
            Fold::Servers => "servers",
            Fold::Usta => "usta",
            Fold::Decisions => "decisions",
            Fold::Hooks => "hooks",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Fold::Memory => say::knowledge::memory(),
            Fold::Skills => say::project::skills(),
            Fold::Agents => say::project::agents(),
            Fold::Servers => say::knowledge::servers(),
            Fold::Usta => say::knowledge::added_by_usta(),
            Fold::Decisions => say::knowledge::decisions(),
            Fold::Hooks => say::knowledge::hooks(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    WorthALook,
    AtStart,
    OnTouch,
    NotLoaded,
}

impl Section {
    pub const ALL: [Section; 4] = [
        Section::WorthALook,
        Section::AtStart,
        Section::OnTouch,
        Section::NotLoaded,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Section::WorthALook => say::knowledge::worth_a_look(),
            Section::AtStart => say::knowledge::at_the_start(),
            Section::OnTouch => say::knowledge::when_a_file_is_touched(),
            Section::NotLoaded => say::knowledge::not_loaded_but_there(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opens {
    pub name: String,
    pub file: Option<PathBuf>,
    pub text: Option<String>,
    pub owner: Owner,
    pub line: usize,
    pub adds: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Nothing,
    Fold(Fold),
    Clash(String),
    AllClashes,
    Quiet(String),
    Open(Opens),
    Kit(KitKind, String),
    Decision(PathBuf),
    Place(MadeIn, String),
    AddRule(String),
    Weigh,
    AskClaude,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Removal {
    Note(PathBuf),
    Kit(KitKind, String),
    Rule(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    pub section: Section,
    pub is_inside: bool,
    pub name: String,
    pub label: Option<String>,
    pub right: Option<String>,
    pub note: Option<String>,
    pub over: Option<String>,
    pub beneath: Option<String>,
    pub is_missing: bool,
    pub is_long: bool,
    pub is_a_word: bool,
    pub is_said: bool,
    pub is_open: Option<bool>,
    pub hint: Option<String>,
    pub act: Act,
    pub removal: Option<Removal>,
}

impl Line {
    pub(super) fn new(
        id: impl Into<String>,
        section: Section,
        name: impl Into<String>,
        act: Act,
    ) -> Self {
        Self {
            id: id.into(),
            section,
            is_inside: false,
            name: name.into(),
            label: None,
            right: None,
            note: None,
            over: None,
            beneath: None,
            is_missing: false,
            is_long: false,
            is_a_word: false,
            is_said: false,
            is_open: None,
            hint: None,
            act,
            removal: None,
        }
    }

    pub fn key(&self) -> u64 {
        key_of(&self.id)
    }

    pub(super) fn is_a_part(&self) -> bool {
        self.is_long || self.is_a_word
    }
}

pub(super) fn key_of(id: &str) -> u64 {
    let mut key: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in id.bytes() {
        key = (key ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    key
}
