use ade_core::{Ended, GateStatus, ProvenCheck, TraceEvent, TracePayload};
use ade_project::Check;
use ade_project::gates::{self, Checked, Outcome, Report};
use ade_words::Told;

const SHOWN_OUTPUT: usize = 16 * 1024;
const NO_SUCH_PROGRAM: i32 = 127;
const NOT_FOUND: &str = "command not found";

pub(super) fn not_run_again(row: TraceEvent, check: &Check) -> TraceEvent {
    let said = ProvenCheck::not_run_again(&check.name);
    row.with_summary(said.clone())
        .with_payload(TracePayload::Gate {
            check: check.name.clone(),
            command: check.run.clone(),
            status: GateStatus::Passed,
            output: said,
            ended: Some(Ended::Passed),
        })
        .finished()
}

pub(super) fn settled(row: TraceEvent, checked: &Checked) -> TraceEvent {
    let status = match checked.outcome {
        Outcome::Passed => GateStatus::Passed,
        Outcome::Skipped => GateStatus::NotRun,
        _ => GateStatus::Failed,
    };
    let ended = match &checked.outcome {
        Outcome::Passed => Ended::Passed,
        Outcome::Failed(Some(NO_SUCH_PROGRAM)) => Ended::NotStarted(NOT_FOUND.to_owned()),
        Outcome::Failed(_) => Ended::Failed,
        Outcome::TimedOut => Ended::TooLong(checked.took.as_secs()),
        Outcome::Skipped => Ended::LeftOut,
        Outcome::Unstartable(why) => Ended::NotStarted(why.clone()),
    };
    let output = gates::ending(&checked.output, SHOWN_OUTPUT).to_owned();
    row.with_summary(format!(
        "{}: {}",
        checked.check.name,
        checked.outcome.label()
    ))
    .with_payload(TracePayload::Gate {
        check: checked.check.name.clone(),
        command: checked.check.run.clone(),
        status,
        output,
        ended: Some(ended),
    })
    .finished()
}

pub(super) fn could_not_run(report: &Report) -> Told {
    let reasons = report
        .failures()
        .map(|checked| format!("{} {}", checked.check.name, checked.outcome.label()))
        .collect::<Vec<_>>()
        .join("; ");
    Told::ChecksCouldNotRun { reasons }
}

pub(super) fn still_failing(report: &Report, tries: u32) -> Told {
    let names = report
        .failures()
        .map(|checked| checked.check.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    match tries {
        0 => Told::ChecksFailed { names },
        tries => Told::ChecksFailedAgain {
            names,
            tries: tries as usize,
        },
    }
}
