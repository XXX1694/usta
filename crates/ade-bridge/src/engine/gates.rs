mod checks;
mod rows;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ade_core::{
    AgentStatus, Ended, EventBus, EventId, GateStatus, Line, TraceEvent, TraceKind, TracePayload,
};
use ade_project::Gates;
use ade_project::gates::{FilesState, Progress, Report};
use ade_words::Told;
use serde_json::json;
use tokio::task::JoinHandle;

use super::Live;
use super::asks::Answer;
use super::turn::Turn;
use crate::agent::Agent;
use crate::describe::said_line;
use crate::visit::Visit;
pub(crate) use checks::Checks;
use rows::{could_not_run, not_run_again, settled, still_failing};

const SUMMARY: usize = 120;
const TRIES_BEFORE_THINKING: u32 = 3;
const LOGS: &str = "usta-checks";
const THINK_AGAIN: &str = "This is the second fix in a row that did not make the same check pass. \
Do not try a third variation. Write down what is known, what was tried and what each try showed. \
Then find the cause anew from that list, with a fresh subagent where you can start one.";

#[derive(Debug)]
pub(crate) enum Step {
    Nothing,
    Unchanged(Gates),
    Progress(Progress),
    Done {
        report: Report,
        told: Option<String>,
        passed: Option<Passed>,
        retries: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Passed {
    plan: Gates,
    files: FilesState,
}

#[derive(Clone, Debug, Default)]
pub(super) struct GateMemory {
    passed: Option<Passed>,
    failed: Vec<String>,
    logs: Option<PathBuf>,
}

impl GateMemory {
    pub(super) fn keeps_logs_in(&mut self, scratch: Option<&Path>) {
        self.logs = scratch.map(|scratch| scratch.join(LOGS));
    }

    pub(super) fn failed_names(&self) -> &[String] {
        &self.failed
    }

    fn learn(&mut self, report: &Report, passed: Option<Passed>) -> bool {
        let failed: Vec<String> = report
            .failures()
            .map(|checked| checked.check.name.clone())
            .collect();
        let again = failed.iter().any(|name| self.failed.contains(name));
        self.failed = failed;
        self.passed = passed;
        again
    }
}

pub(super) struct GateRun {
    visit: Visit,
    number: u64,
    answer: Option<Answer>,
    task: JoinHandle<()>,
    looked: TraceEvent,
    rows: HashMap<String, TraceEvent>,
    said: Line,
}

impl Live {
    pub(super) fn stop_asked(
        &mut self,
        visit: Visit,
        last: Option<&str>,
        answer: Answer,
        checks: &Checks,
        bus: &EventBus,
    ) {
        if self.compaction.is_some() {
            let _ = answer.send(None);
            self.rest_as_before();
            return;
        }
        self.turn_is_past(&Agent::Main, bus);
        self.drop_checks(bus);
        self.conclude(last, bus);
        let said = last
            .map(|last| said_line(last, SUMMARY))
            .filter(|said| !said.is_empty())
            .map_or_else(|| Told::Finished.into(), Line::from);
        let checkable = self.crew.line().is_none();
        let Some(project) = self.session.project_id.filter(|_| checkable) else {
            let _ = answer.send(None);
            self.forgets_the_pass();
            self.end_turn(said);
            return;
        };
        let folder = self.session.project_root.clone();
        let number = visit.number;
        self.gate = Some(GateRun {
            visit,
            number,
            answer: Some(answer),
            looked: self.trace(TraceKind::GateCheck, ""),
            task: checks.start(
                self.session.id,
                number,
                project,
                folder,
                self.gate_memory.clone(),
            ),
            rows: HashMap::new(),
            said,
        });
    }

    pub(super) fn checked(&mut self, number: u64, step: Step, bus: &EventBus) {
        if self.gate.as_ref().is_none_or(|run| run.number != number) {
            return;
        }
        match step {
            Step::Nothing => {
                let said = self.gate.as_ref().map(|run| run.said.clone());
                self.drop_checks(bus);
                self.end_turn(said.unwrap_or_else(|| Told::Finished.into()));
            }
            Step::Unchanged(plan) => {
                if let Some(mut run) = self.gate.take() {
                    for check in &plan.checks {
                        let row = run.looked.clone().with_id(EventId::new());
                        bus.publish_trace(not_run_again(row, check));
                    }
                    release(&mut run, None);
                    self.gate_tries = 0;
                    self.session.gate_status = GateStatus::Passed;
                    self.end_turn(run.said);
                }
            }
            Step::Progress(Progress::Started(check)) => {
                let row = self
                    .trace(
                        TraceKind::GateCheck,
                        Told::CheckRuns {
                            name: check.name.clone(),
                        },
                    )
                    .with_payload(TracePayload::Gate {
                        check: check.name.clone(),
                        command: check.run.clone(),
                        status: GateStatus::Running,
                        output: String::new(),
                        ended: None,
                    });
                bus.publish_trace(row.clone());
                if let Some(run) = self.gate.as_mut() {
                    run.rows.insert(check.name.clone(), row);
                }
                self.session.gate_status = GateStatus::Running;
                self.working(Told::Checking {
                    name: check.name.clone(),
                });
            }
            Step::Progress(Progress::Finished(checked)) => {
                let started = self
                    .gate
                    .as_mut()
                    .and_then(|run| run.rows.remove(&checked.check.name));
                let row = started.unwrap_or_else(|| self.trace(TraceKind::GateCheck, ""));
                bus.publish_trace(settled(row, &checked));
            }
            Step::Done {
                report,
                told,
                passed,
                retries,
            } => {
                let Some(mut run) = self.gate.take() else {
                    return;
                };
                let failed_before = self.gate_memory.learn(&report, passed);
                let Some(mut failures) = told else {
                    release(&mut run, None);
                    self.gate_tries = 0;
                    if report.passed() {
                        self.session.gate_status = GateStatus::Passed;
                        self.end_turn(run.said);
                    } else {
                        self.turn = Turn::Over;
                        self.session.gate_status = GateStatus::Failed;
                        self.session.agent_status = AgentStatus::GateFailed;
                        self.session.does(run.said);
                        self.session.asks_for(could_not_run(&report));
                    }
                    return;
                };
                self.session.gate_status = GateStatus::Failed;
                if self.gate_tries < retries {
                    self.gate_tries += 1;
                    if failed_before && self.gate_tries == TRIES_BEFORE_THINKING {
                        failures = format!("{failures}\n\n{THINK_AGAIN}");
                    }
                    release(
                        &mut run,
                        Some(json!({ "decision": "block", "reason": failures })),
                    );
                    self.working(Told::FixingChecks);
                } else {
                    release(&mut run, None);
                    self.turn = Turn::Over;
                    self.session.agent_status = AgentStatus::GateFailed;
                    self.session.does(run.said);
                    self.session
                        .asks_for(still_failing(&report, self.gate_tries));
                }
            }
        }
    }

    pub(super) fn checks_abandoned(&mut self, visit: &Visit, bus: &EventBus) {
        if self.gate.as_ref().is_some_and(|run| run.visit == *visit) {
            self.drop_checks(bus);
            self.end_turn(Told::ChecksStopped);
        }
    }

    pub(super) fn let_go(&mut self) {
        for ask in &mut self.asks {
            ask.let_go();
        }
        if let Some(run) = self.gate.as_mut() {
            run.stop();
        }
    }

    pub(super) fn forgets_the_pass(&mut self) {
        if self.session.gate_status == GateStatus::Passed {
            self.session.gate_status = GateStatus::NotRun;
        }
    }

    pub(super) fn files_went_back(&mut self, fact: String) {
        self.brought_back = Some(fact);
        if self.session.gate_status != GateStatus::Running {
            self.session.gate_status = GateStatus::NotRun;
        }
    }

    pub(super) fn drop_checks(&mut self, bus: &EventBus) {
        if self.session.gate_status == GateStatus::Running {
            self.session.gate_status = GateStatus::NotRun;
        }
        let Some(mut run) = self.gate.take() else {
            return;
        };
        run.stop();
        self.session.gate_status = GateStatus::NotRun;
        for (_, row) in run.rows.drain() {
            let stopped = match row.payload.clone() {
                TracePayload::Gate { check, command, .. } => TracePayload::Gate {
                    check,
                    command,
                    status: GateStatus::NotRun,
                    output: String::new(),
                    ended: Some(Ended::Stopped),
                },
                other => other,
            };
            bus.publish_trace(row.with_payload(stopped).finished());
        }
    }
}

impl GateRun {
    pub(super) fn is_asked_again(&mut self, visit: &Visit, answer: Answer) -> Option<Answer> {
        if !self.visit.is_about(visit) {
            return Some(answer);
        }
        self.visit = visit.clone();
        if let Some(gone) = self.answer.replace(answer) {
            let _ = gone.send(None);
        }
        None
    }

    fn stop(&mut self) {
        self.task.abort();
        release(self, None);
    }
}

fn release(run: &mut GateRun, decision: Option<serde_json::Value>) {
    if let Some(answer) = run.answer.take() {
        let _ = answer.send(decision);
    }
}
