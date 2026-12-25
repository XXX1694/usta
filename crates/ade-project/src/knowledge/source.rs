use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Owner {
    Organization,
    Mine,
    Project,
    MineHere,
    Plugin(String),
    Usta,
}

impl Owner {
    pub fn is_written_here(&self) -> bool {
        matches!(self, Owner::Mine | Owner::Project | Owner::MineHere)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sort {
    Rules,
    Memory,
    Skill,
    Agent,
    Server,
    Hook,
    Told,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loads {
    AtStart,
    OnTouch(Vec<String>),
    Runs,
    Not(NotLoaded),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotLoaded {
    Excluded,
    TooBig,
    TooDeep,
    WaitsForApproval,
    NotTrusted,
    SwitchedOff,
    ByHandOnly,
    Overshadowed,
    Unreadable,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Included {
    pub by: PathBuf,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub sort: Sort,
    pub owner: Owner,
    pub name: String,
    pub about: String,
    pub file: Option<PathBuf>,
    pub included: Option<Included>,
    pub loads: Loads,
    pub tokens: Option<usize>,
    pub lines: usize,
    pub letters: usize,
    pub seen_at: Option<SystemTime>,
}

impl Source {
    pub(super) fn new(sort: Sort, owner: Owner, name: impl Into<String>, loads: Loads) -> Self {
        Self {
            sort,
            owner,
            name: name.into(),
            about: String::new(),
            file: None,
            included: None,
            loads,
            tokens: None,
            lines: 0,
            letters: 0,
            seen_at: None,
        }
    }

    pub fn is_there_from_the_start(&self) -> bool {
        self.loads == Loads::AtStart
    }
}
