use ade_core::{GateStatus, ProvenCheck, TraceEvent, TracePayload};
use ade_project::Check;
use ade_project::gates::{self, Checked, Outcome, Report};

const SHOWN_OUTPUT: usize = 16 * 1024;

pub(super) fn not_run_again(row: TraceEvent, check: &Check) -> TraceEvent {
    let said = ProvenCheck::not_run_again(&check.name);
    row.with_summary(said.clone())
        .with_payload(TracePayload::Gate {
            check: check.name.clone(),
            command: check.run.clone(),
            status: GateStatus::Passed,
            output: said,
        })
        .finished()
}

pub(super) fn settled(row: TraceEvent, checked: &Checked) -> TraceEvent {
    let status = match checked.outcome {
        Outcome::Passed => GateStatus::Passed,
        Outcome::Skipped => GateStatus::NotRun,
        _ => GateStatus::Failed,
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
    })
    .finished()
}

pub(super) fn could_not_run(report: &Report) -> String {
    let reasons = report
        .failures()
        .map(|checked| format!("{} {}", checked.check.name, checked.outcome.label()))
        .collect::<Vec<_>>()
        .join("; ");
    format!("Checks could not run: {reasons}")
}

pub(super) fn still_failing(report: &Report, tries: u32) -> String {
    let names = report
        .failures()
        .map(|checked| checked.check.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    match tries {
        0 => format!("{names} failed"),
        1 => format!("{names} failed again after 1 retry"),
        tries => format!("{names} failed again after {tries} retries"),
    }
}
