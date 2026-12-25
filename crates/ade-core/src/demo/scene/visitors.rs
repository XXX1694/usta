use chrono::{DateTime, Utc};

use super::beat::{Beat, Cue, Move, Request, Role, Who};
use super::cast::HARBOR;
use crate::asked::AskedKind;
use crate::demo::script::Step;
use crate::guest::{Can, Guest, GuestCommand, Setting, SettingChoice, SettingKind};
use crate::session::{AgentKind, AgentStatus, DiffStat, TaskSession};
use crate::trouble::{Cause, Trouble};

const PROMPT: &str = "The total is a cent off when three people split a bill. Fix it.";
const TESTS: &str = "flutter test test/expenses";
const OLD_BUILD: &str = "rm -rf build/old_reports";

pub(super) struct Visitor {
    name: &'static str,
    always_asks: bool,
    is_able: bool,
    ran_unasked: Option<&'static str>,
}

fn setting(kind: SettingKind, id: &str, names: [&str; 2]) -> Setting {
    let choice = |name: &str| SettingChoice {
        value: name.to_lowercase(),
        name: name.to_owned(),
    };
    Setting {
        id: Some(id.to_owned()),
        kind,
        name: id.to_owned(),
        now: names[0].to_lowercase(),
        choices: names.map(choice).into(),
    }
}

impl Visitor {
    fn can(&self) -> Can {
        if !self.is_able {
            return Can::default();
        }
        Can {
            takes_pictures: true,
            goes_on: true,
            plans: true,
            tells_its_room: true,
            settings: vec![
                setting(SettingKind::Mode, "Mode", ["Default", "Plan"]),
                setting(SettingKind::Model, "Model", ["Pro 3", "Flash 3"]),
            ],
            commands: vec![GuestCommand {
                name: "memory".to_owned(),
                about: String::new(),
            }],
            ..Can::default()
        }
    }

    pub(super) fn joins(&self, session: &mut TaskSession, now: DateTime<Utc>) {
        let mut guest = Guest::named(self.name.to_lowercase(), self.name);
        guest.always_asks = self.always_asks;
        guest.can = self.can();
        session.agent = AgentKind::Acp;
        session.guest = Some(guest);
        session.model = None;
        session.effort = None;
        session.orchestrates = false;
        session.plan = None;
        session.trouble = self.ran_unasked.map(|line| Trouble {
            since: now,
            ..Trouble::new(Cause::RanUnasked).with_words(line)
        });
    }
}

const FOUND: &[Step] = &[
    Step::Say("I'll look at how the shares are rounded first."),
    Step::Tool {
        tool: "Read",
        target: "lib/expenses/split.dart",
        output: "List<Money> split(Money total, int people) {",
        millis: 500,
        tokens: 340,
    },
    Step::Edit {
        path: "lib/expenses/split.dart",
        added: 4,
        removed: 1,
        diff: "@@ -12,2 +12,5 @@ List<Money> split(Money total, int people) {\n-  return List.filled(people, total / people);\n+  final share = total ~/ people;\n+  final left = total - share * people;\n+  return [share + left, for (var i = 1; i < people; i++) share];\n+",
    },
];

const VISITING: Role = Role {
    key: 31,
    project: HARBOR,
    title: "Split without the lost cent",
    prompt: PROMPT,
    branch: "fix/lost-cent",
    slot: Some(3),
    agent: AgentKind::Acp,
    orchestrates: false,
    effort: None,
    diff: DiffStat {
        added: 4,
        removed: 1,
        files: 1,
    },
    context: 61_000,
    plan: None,
    began: 260,
    heard: 6,
    ..Role::CLAUDE
};

pub(super) const ABLE: Role = Role {
    status: AgentStatus::ReadyForReview,
    activity: Some("Ready for review"),
    visitor: Some(&Visitor {
        name: "Gemini CLI",
        always_asks: true,
        is_able: true,
        ran_unasked: None,
    }),
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(FOUND),
        Beat::Play(&[Step::Say(
            "The remainder now goes to the first person, so the shares add up to the total again.",
        )]),
    ],
    ..VISITING
};

pub(super) const POOR: Role = Role {
    title: "New session",
    prompt: "",
    status: AgentStatus::Idle,
    diff: DiffStat {
        added: 0,
        removed: 0,
        files: 0,
    },
    context: 0,
    visitor: Some(&Visitor {
        name: "Antigravity",
        always_asks: false,
        is_able: false,
        ran_unasked: None,
    }),
    ..VISITING
};

pub(super) const ASKING: Role = Role {
    status: AgentStatus::NeedsYou,
    activity: Some("Waiting for an answer"),
    attention: Some("Allow Bash: flutter test test/expenses"),
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(FOUND),
        Beat::Request(Request {
            tool: "Bash",
            detail: TESTS,
            kind: AskedKind::Command,
            path: None,
            text: TESTS,
            always: "allows the command \"flutter test test/expenses\" without asking for the rest of the session",
        }),
    ],
    cues: &[Cue {
        after: 700,
        moves: &[Move::Does(
            Who::Main,
            &Step::Shell {
                command: TESTS,
                output: "00:03 +15: All tests passed!",
                exit_code: 0,
                millis: 2_600,
            },
        )],
    }],
    ..ABLE
};

pub(super) const STOPPED: Role = Role {
    status: AgentStatus::NeedsYou,
    activity: None,
    visitor: Some(&Visitor {
        name: "Antigravity",
        always_asks: false,
        is_able: true,
        ran_unasked: Some(OLD_BUILD),
    }),
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(FOUND),
        Beat::Play(&[Step::Shell {
            command: OLD_BUILD,
            output: "",
            exit_code: 0,
            millis: 200,
        }]),
    ],
    ..VISITING
};
