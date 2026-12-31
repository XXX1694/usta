use std::borrow::Cow;

use serde_json::Value;
use uuid::Uuid;

use super::visitors::Visitor;
use crate::asked::AskedKind;
use crate::demo::script::Step;
use crate::guard;
use crate::ids::{EventId, ProjectId, SessionId};
use crate::model::Effort;
use crate::session::{AgentKind, AgentStatus, DiffStat, GateStatus, PermissionMode};
use crate::strangers::Strangers;
use crate::wish::{self, Place, Wish};

const VERSION: u128 = 0x4000_8000 << 48;
const PROJECT: u32 = 0xf000_0000;

fn numbered(place: u32, number: u32) -> Uuid {
    Uuid::from_u128(u128::from(place) << 96 | VERSION | u128::from(number))
}

pub(super) fn session_id(key: u32) -> SessionId {
    SessionId::from_uuid(numbered(key, 0))
}

pub(super) fn event_id(key: u32, number: u32) -> EventId {
    EventId::from_uuid(numbered(key, number))
}

pub(super) fn project_id(index: u32) -> ProjectId {
    ProjectId::from_uuid(numbered(PROJECT + index, 0))
}

pub(super) struct Role {
    pub key: u32,
    pub project: usize,
    pub title: &'static str,
    pub prompt: &'static str,
    pub branch: &'static str,
    pub slot: Option<u8>,
    pub agent: AgentKind,
    pub model: &'static str,
    pub effort: Option<Effort>,
    pub orchestrates: bool,
    pub mode: PermissionMode,
    pub status: AgentStatus,
    pub gate: GateStatus,
    pub diff: DiffStat,
    pub activity: Option<&'static str>,
    pub attention: Option<&'static str>,
    pub tasks: &'static [&'static str],
    pub context: u64,
    pub plan: Option<(u8, u8)>,
    pub began: u32,
    pub heard: u32,
    pub turn: u32,
    pub text_by: &'static [&'static str],
    pub visitor: Option<&'static Visitor>,
    pub beats: &'static [Beat],
    pub cues: &'static [Cue],
}

impl Role {
    pub(super) const CLAUDE: Role = Role {
        key: 0,
        project: 0,
        title: "",
        prompt: "",
        branch: "",
        slot: None,
        agent: AgentKind::Claude,
        model: "Opus 5.5",
        effort: Some(Effort::High),
        orchestrates: true,
        mode: PermissionMode::Auto,
        status: AgentStatus::Working,
        gate: GateStatus::NotRun,
        diff: DiffStat {
            added: 0,
            removed: 0,
            files: 0,
        },
        activity: None,
        attention: None,
        tasks: &[],
        context: 9_400,
        plan: Some((41, 18)),
        began: 0,
        heard: 4,
        turn: 0,
        text_by: &[],
        visitor: None,
        beats: &[],
        cues: &[],
    };

    pub(super) fn strangers(&self) -> Option<Strangers> {
        let mut known = Strangers::default();
        for login in self.text_by {
            known.meet(&Strangers::person(login));
        }
        known.are_watched().then_some(known)
    }
}

pub(super) enum Beat {
    Prompt(&'static str),
    Play(&'static [Step]),
    Crew(&'static [Helper]),
    Acts(&'static [Act]),
    Request(Request),
    Question {
        question: &'static str,
        options: &'static [&'static str],
        about: &'static [&'static str],
    },
    Doing(&'static Step),
    Retold(&'static Role),
}

impl Beat {
    pub(super) fn is_over(&self) -> bool {
        match self {
            Beat::Prompt(_) | Beat::Play(_) | Beat::Acts(_) | Beat::Retold(_) => true,
            Beat::Crew(helpers) => helpers
                .iter()
                .all(|helper| matches!(helper.ending, Ending::Reported(_))),
            Beat::Request(_) | Beat::Question { .. } | Beat::Doing(_) => false,
        }
    }
}

pub(super) struct Helper {
    pub role: &'static str,
    pub task: &'static str,
    pub seconds: u32,
    pub steps: &'static [Step],
    pub ending: Ending,
}

pub(super) struct Hire {
    pub id: &'static str,
    pub name: Option<&'static str>,
    pub role: &'static str,
    pub task: &'static str,
}

pub(super) struct Act(pub u32, pub Move);

pub(super) enum Ending {
    Reported(&'static str),
    Doing(&'static Step),
    Asking(Request),
}

#[derive(Clone, Copy)]
pub(super) struct Request {
    pub tool: &'static str,
    pub detail: &'static str,
    pub kind: AskedKind,
    pub path: Option<&'static str>,
    pub text: &'static str,
    pub always: &'static str,
}

impl Request {
    pub(super) fn wish(&self, strangers: Option<&Strangers>) -> Wish {
        let wish = wish::of(self.text);
        let wish = match guard::asks(self.text, Place::default()) {
            Some(guard) => wish.guarded(guard),
            None => wish,
        };
        match strangers.filter(|_| !wish::only_looks(self.text, Place::default())) {
            Some(strangers) => wish.beside(strangers.clone()),
            None => wish,
        }
    }
}

pub(super) struct Cue {
    pub after: u32,
    pub moves: &'static [Move],
}

#[derive(Clone, Copy)]
pub(super) enum Who {
    Main,
    Helper(usize),
}

pub(super) enum Move {
    Does(Who, &'static Step),
    Begins(Who, &'static Step),
    Ends(Who),
    Reports(usize, &'static str),
    Asks(usize, &'static Request, &'static str),
    Turns {
        status: AgentStatus,
        activity: &'static str,
    },
    Calls(Who, &'static [Call]),
    Hires(Who, &'static Hire),
    Writes {
        by: Who,
        to: Who,
        line: &'static str,
        text: &'static str,
        wakes: bool,
    },
    HandsIn(usize, &'static str, u64),
    Fails(usize, &'static str),
    Puts {
        question: &'static str,
        options: &'static [&'static str],
        about: &'static [&'static str],
    },
    Shows(Shows),
    Tells(Telling),
    Queues(Night),
    Rests,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shows {
    Chat,
    Phone,
    Home,
    Changes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Night {
    Falls,
    IsOver,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Telling {
    #[default]
    Gives,
    Works,
    Oversees,
    Checks,
    Sleeps,
    Wakes,
    Calls,
    Ready,
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub tool: Cow<'static, str>,
    given: Cow<'static, str>,
}

impl Call {
    pub(super) const fn of(tool: &'static str, given: &'static str) -> Self {
        Self {
            tool: Cow::Borrowed(tool),
            given: Cow::Borrowed(given),
        }
    }

    pub fn told(tool: &str, given: &str) -> Self {
        Self {
            tool: Cow::Owned(tool.to_owned()),
            given: Cow::Owned(given.to_owned()),
        }
    }

    pub fn arguments(&self) -> Value {
        serde_json::from_str(&self.given).unwrap_or_default()
    }
}

pub(super) const fn called(tool: &'static str, target: &'static str) -> Step {
    Step::Tool {
        tool,
        target,
        output: "Done.",
        millis: 1_000,
        tokens: 300,
    }
}

pub(super) const fn on_the_phone(action: &'static str, detail: &'static str) -> Step {
    Step::Device {
        platform: "ios",
        action,
        detail,
    }
}
