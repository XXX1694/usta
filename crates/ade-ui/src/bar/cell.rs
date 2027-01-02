use gpui_kit::assets::IconName;

use crate::ids;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum What {
    Settings,
    Fault,
    Branch,
    Changes,
    Checks,
    Pr,
    Context,
    Server,
    Place,
    Services,
    Port,
    Queue,
    Missed,
    Agents,
    Plan,
    Version,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Turn {
    NameOfTheBranch,
    Port,
    LongWords,
    Context,
    Services,
    WhoWorks,
    Server,
    Place,
    CalmPr,
    Queue,
    FineChecks,
    WordsOfThePr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Gear,
    Branch,
    Waits,
    Failed,
    Fault(IconName),
    Offline,
    Feather,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub sign: Option<Sign>,
    pub text: String,
    pub is_bright: bool,
    pub gives_way: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub what: What,
    pub runs: Vec<Run>,
    pub at_length: Option<Vec<Run>>,
    pub shorter: Option<(Turn, Vec<Run>)>,
    pub goes: Option<Turn>,
    pub tip: Vec<String>,
    pub spoken: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub left: Vec<Cell>,
    pub right: Vec<Cell>,
}

pub(super) fn is_a_figure(part: &str) -> bool {
    part.contains(|letter: char| letter.is_ascii_digit())
}

impl What {
    pub fn id(self) -> &'static str {
        match self {
            Self::Settings => ids::BAR_SETTINGS,
            Self::Fault => ids::BAR_FAULT,
            Self::Branch => ids::BAR_BRANCH,
            Self::Changes => ids::BAR_CHANGES,
            Self::Checks => ids::BAR_CHECKS,
            Self::Pr => ids::BAR_PR,
            Self::Context => ids::BAR_CONTEXT,
            Self::Server => ids::BAR_SERVER,
            Self::Place => ids::BAR_PLACE,
            Self::Services => ids::BAR_SERVICES,
            Self::Port => ids::BAR_PORT,
            Self::Queue => ids::BAR_QUEUE,
            Self::Missed => ids::TITLE_MISSED,
            Self::Agents => ids::BAR_AGENTS,
            Self::Plan => ids::BAR_PLAN,
            Self::Version => ids::BAR_VERSION,
        }
    }
}

impl Run {
    pub fn quiet(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    pub fn bright(text: impl Into<String>) -> Self {
        Self {
            is_bright: true,
            ..Self::quiet(text)
        }
    }

    pub fn signed(self, sign: Sign) -> Self {
        Self {
            sign: Some(sign),
            ..self
        }
    }

    pub fn parts(&self) -> Vec<&str> {
        match self.gives_way {
            true => vec![&self.text],
            false => self.text.split(' ').filter(|it| !it.is_empty()).collect(),
        }
    }
}

impl Cell {
    pub fn new(what: What, runs: Vec<Run>, spoken: impl Into<String>) -> Self {
        Self {
            what,
            runs,
            at_length: None,
            shorter: None,
            goes: None,
            tip: Vec::new(),
            spoken: spoken.into(),
        }
    }

    pub fn at_length(mut self, runs: Vec<Run>) -> Self {
        self.at_length = Some(runs);
        self
    }

    pub fn shorter(mut self, at: Turn, runs: Vec<Run>) -> Self {
        self.shorter = Some((at, runs));
        self
    }

    pub fn goes(mut self, at: Turn) -> Self {
        self.goes = Some(at);
        self
    }

    pub fn tells(mut self, tip: impl IntoIterator<Item = String>) -> Self {
        self.tip = tip.into_iter().collect();
        self
    }

    pub fn shown(&self) -> String {
        let runs: Vec<&str> = self.runs.iter().map(|run| run.text.as_str()).collect();
        runs.join(" ")
    }
}

impl Row {
    pub fn cells(&self) -> impl Iterator<Item = &Cell> {
        self.left.iter().chain(&self.right)
    }
}
