use crate::asked::AskedKind;
use crate::model::Effort;
use crate::project::Surface;
use crate::session::{AgentKind, AgentStatus};

pub(super) const CONTEXT_WINDOW: u64 = 200_000;

pub(super) struct ProjectSpec {
    pub name: &'static str,
    pub stack: &'static str,
    pub surfaces: &'static [Surface],
    pub max_slots: u8,
    pub tracks: &'static [Track],
    pub past: Option<PastSession>,
}

pub(super) struct PastSession {
    pub title: &'static str,
    pub prompt: &'static str,
    pub branch: &'static str,
    pub model: &'static str,
    pub effort: Effort,
    pub ended: AgentStatus,
    pub minutes_ago: i64,
    pub diff: (u32, u32, u32),
}

pub(super) struct Track {
    pub agent: AgentKind,
    pub model: &'static str,
    pub effort: Option<Effort>,
    pub slot: Option<u8>,
    pub start_after_millis: u64,
    pub pace_percent: u32,
    pub plan: (u8, u8),
    pub jobs: &'static [Job],
}

pub(super) struct Job {
    pub title: &'static str,
    pub prompt: &'static str,
    pub branch: &'static str,
    pub opening: &'static str,
    pub closing: &'static str,
    pub tasks: &'static [&'static str],
    pub steps: &'static [Step],
}

pub(super) struct Part {
    pub role: &'static str,
    pub text: &'static str,
    pub steps: &'static [Step],
    pub ended: &'static str,
    pub report: &'static str,
}

pub(super) enum Step {
    Begin {
        role: &'static str,
        text: &'static str,
    },
    End(&'static str),
    Think(&'static str),
    Say(&'static str),
    Tool {
        tool: &'static str,
        target: &'static str,
        output: &'static str,
        millis: u64,
        tokens: u64,
    },
    Edit {
        path: &'static str,
        added: u32,
        removed: u32,
        diff: &'static str,
    },
    Shell {
        command: &'static str,
        output: &'static str,
        exit_code: i32,
        millis: u64,
    },
    Gate {
        check: &'static str,
        command: &'static str,
        passed: bool,
        verdict: &'static str,
        output: &'static str,
        millis: u64,
    },
    Ask {
        tool: &'static str,
        detail: &'static str,
        wait_millis: u64,
    },
    Review {
        tool: &'static str,
        detail: &'static str,
        kind: AskedKind,
        path: &'static str,
        text: &'static str,
        wait_millis: u64,
    },
    Question {
        question: &'static str,
        options: &'static [&'static str],
        wait_millis: u64,
    },
    Device {
        platform: &'static str,
        action: &'static str,
        detail: &'static str,
    },
    Draw {
        key: &'static str,
        title: &'static str,
        drawing: &'static str,
    },
    Together(&'static [Part]),
    TaskStart(usize),
    TaskDone(usize),
}
