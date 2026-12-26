use super::beat::{Beat, Role};
use super::cast::HARBOR;
use crate::demo::harbor_fixes::TRIP_TOTALS as JOB;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const SORT: Step = Step::Edit {
    path: "lib/trips/trip_summary.dart",
    added: 4,
    removed: 1,
    diff: "@@ -41,4 +41,7 @@ class TripSummary {\n     }\n-    return totals;\n+    final sorted = totals.entries.toList()\n+      ..sort((one, other) => other.value.compareTo(one.value));\n+\n+    return Map.fromEntries(sorted);\n   }",
};

pub(super) const ROLE: Role = Role {
    key: 42,
    project: HARBOR,
    title: JOB.title,
    prompt: JOB.prompt,
    branch: JOB.branch,
    slot: Some(3),
    status: AgentStatus::ReadyForReview,
    gate: GateStatus::Passed,
    activity: Some("Ready for review"),
    tasks: JOB.tasks,
    context: 41_200,
    began: 1_900,
    heard: 70,
    beats: &[
        Beat::Prompt(JOB.prompt),
        Beat::Play(&[Step::Say(JOB.opening)]),
        Beat::Play(JOB.steps),
        Beat::Play(&[Step::Say(JOB.closing)]),
        Beat::Prompt("Put the largest total first."),
        Beat::Play(&[
            Step::Say("I sort the entries by their sums, the map keeps that order."),
            SORT,
            Step::Gate {
                check: "tests",
                command: "flutter test test/trips",
                passed: true,
                verdict: "tests passed (12)",
                output: "00:02 +12: All tests passed!",
                millis: 2_200,
            },
            Step::Say("The largest total comes first now."),
        ]),
    ],
    ..Role::CLAUDE
};
