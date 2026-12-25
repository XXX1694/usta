use chrono::TimeDelta;

use super::beat::{Beat, Role};
use super::cast::HARBOR;
use crate::bus::BusEvent;
use crate::checkpoint::{
    Checkpoint, CheckpointNews, Foreseen, GoBack, Mine, Moment, Stays, WentBack,
};
use crate::demo::harbor_fixes::TRIP_TOTALS as JOB;
use crate::demo::script::Step;
use crate::ids::SessionId;
use crate::proof::ProvenChange;
use crate::session::{AgentStatus, DiffStat, GateStatus, Stage};
use crate::time;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

pub(super) const ROLE: Role = Role {
    key: 22,
    project: HARBOR,
    title: JOB.title,
    prompt: JOB.prompt,
    branch: JOB.branch,
    slot: Some(3),
    status: AgentStatus::ReadyForReview,
    gate: GateStatus::Passed,
    diff: DiffStat {
        added: 34,
        removed: 10,
        files: 2,
    },
    activity: Some("Ready for review"),
    tasks: JOB.tasks,
    context: 38_600,
    began: 2_400,
    heard: 40,
    beats: &[
        Beat::Prompt(JOB.prompt),
        Beat::Play(&[Step::Say(JOB.opening)]),
        Beat::Play(JOB.steps),
        Beat::Play(&[
            Step::Say(JOB.closing),
            Step::Shell {
                command: "git commit -am 'Show one total per currency'",
                output: "",
                exit_code: 0,
                millis: 300,
            },
            Step::Shell {
                command: "git push",
                output: "",
                exit_code: 0,
                millis: 1_900,
            },
        ]),
        Beat::Prompt("Sort the totals by amount."),
        Beat::Play(&[Step::Say(
            "The largest total comes first now, and the currencies with nothing in them are left out.",
        )]),
        Beat::Prompt("Leave my notes alone and tell me what the tests cover."),
        Beat::Play(&[Step::Say(
            "Eleven tests: one currency, three of them, none at all, and the rounding of yen.",
        )]),
        Beat::Prompt("Thanks, that is all for now."),
        Beat::Play(&[Step::Say("The branch is ready for review.")]),
    ],
    ..Role::CLAUDE
};

pub(super) const BUSY: Role = Role {
    status: AgentStatus::Working,
    activity: Some("Running flutter test"),
    turn: 21,
    ..ROLE
};

#[derive(Clone, Debug, Default)]
pub struct Returns {
    pub points: Vec<(Checkpoint, Foreseen)>,
}

fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn mine(path: &str, agent_too: bool) -> Mine {
    Mine {
        path: path.to_owned(),
        agent_too,
    }
}

fn counted(path: &str, added: u32, removed: u32) -> ProvenChange {
    ProvenChange {
        path: path.to_owned(),
        added,
        removed,
    }
}

fn everything() -> Foreseen {
    Foreseen {
        change: paths(&[
            "lib/trips/trip_summary.dart",
            "lib/trips/trip_summary_card.dart",
            "lib/trips/trip_repository.dart",
            "lib/trips/currency_total.dart",
            "lib/l10n/app_en.arb",
            "lib/l10n/app_ru.arb",
            "pubspec.yaml",
            "pubspec.lock",
            "docs/notes.md",
        ]),
        go: paths(&[
            "lib/trips/total_row.dart",
            "test/trips/trip_summary_test.dart",
        ]),
        come_again: paths(&["lib/trips/mixed_total.dart"]),
        mine: vec![
            mine("lib/trips/trip_summary_card.dart", true),
            mine("docs/notes.md", false),
        ],
        stay: vec![
            (".env".to_owned(), Stays::Ignored),
            ("assets/intro.mov".to_owned(), Stays::TooLarge),
        ],
        counts: vec![
            counted("lib/trips/trip_summary.dart", 6, 21),
            counted("lib/trips/trip_summary_card.dart", 4, 13),
            counted("lib/trips/trip_repository.dart", 2, 9),
            counted("lib/trips/currency_total.dart", 0, 18),
            counted("lib/l10n/app_en.arb", 0, 3),
            counted("lib/l10n/app_ru.arb", 0, 3),
            counted("lib/trips/total_row.dart", 0, 44),
            counted("test/trips/trip_summary_test.dart", 0, 61),
            counted("lib/trips/mixed_total.dart", 27, 0),
            counted("docs/notes.md", 0, 5),
        ],
        knows_mine: true,
        commits_stay: true,
        ..Foreseen::default()
    }
}

fn nobody_else() -> Foreseen {
    Foreseen {
        change: paths(&["lib/trips/trip_summary.dart"]),
        go: paths(&["lib/trips/total_row.dart"]),
        counts: vec![
            counted("lib/trips/trip_summary.dart", 1, 4),
            counted("lib/trips/total_row.dart", 0, 44),
        ],
        knows_mine: true,
        ..Foreseen::default()
    }
}

fn only_mine() -> Foreseen {
    Foreseen {
        change: paths(&["docs/notes.md"]),
        mine: vec![mine("docs/notes.md", false)],
        counts: vec![counted("docs/notes.md", 0, 5)],
        knows_mine: true,
        ..Foreseen::default()
    }
}

fn nothing() -> Foreseen {
    Foreseen {
        knows_mine: true,
        ..Foreseen::default()
    }
}

impl Returns {
    pub(super) fn of(events: &[BusEvent], session: SessionId) -> Self {
        let asked = events.iter().filter_map(|event| match event {
            BusEvent::Trace(event) => Some(event),
            _ => None,
        });
        let asked =
            asked.filter(|event| event.session_id == session && event.kind == TraceKind::Prompt);
        let cases = [everything(), nobody_else(), only_mine(), nothing()];
        let points = asked.zip(cases).map(|(event, foreseen)| {
            let point = Checkpoint {
                id: event.id.to_string(),
                note: event.summary.clone(),
                taken_at: event.started_at - TimeDelta::seconds(1),
                left_out: Vec::new(),
                late: false,
                moment: Moment::Before,
            };
            (point, foreseen)
        });
        Self {
            points: points.collect(),
        }
    }

    pub fn plays(&mut self, wanted: &GoBack) -> Vec<BusEvent> {
        let mut points = self.points.iter();
        let Some((to, foreseen)) = points.find(|(point, _)| point.id == wanted.checkpoint) else {
            return Vec::new();
        };
        let (to, foreseen) = (to.clone(), foreseen.clone());
        let saved = Checkpoint {
            id: format!("before-{}", to.id),
            note: String::new(),
            taken_at: time::now(),
            left_out: Vec::new(),
            late: false,
            moment: Moment::Saved,
        };
        let goes = |all: &[String]| -> Vec<String> {
            let all = all.iter().filter(|path| !wanted.leave.contains(path));
            all.cloned().collect()
        };
        let (change, come_again) = (goes(&foreseen.change), goes(&foreseen.come_again));
        let went = WentBack {
            to: to.id,
            saved: saved.clone(),
            written: [change.clone(), come_again.clone()].concat(),
            removed: goes(&foreseen.go),
            kept: Vec::new(),
            failed: Vec::new(),
            left_mine: wanted.leave.clone(),
            commits_stay: foreseen.commits_stay,
        };
        let before = Foreseen {
            change,
            go: come_again,
            come_again: went.removed.clone(),
            counts: foreseen.counts,
            knows_mine: true,
            ..Foreseen::default()
        };
        self.points.push((saved.clone(), before));
        let row = TraceEvent::new(
            wanted.session_id,
            Stage::Direct,
            "claude",
            TraceKind::ToolCall,
            "Return",
        )
        .with_payload(TracePayload::WentBack {
            to: to.taken_at,
            before: saved,
        });
        vec![
            BusEvent::Trace(row.finished().into()),
            BusEvent::Checkpoint(wanted.session_id, CheckpointNews::WentBack(went).into()),
        ]
    }
}
