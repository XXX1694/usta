mod rows;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::{
    AgentStatus, EventBus, EventId, GateStatus, ProjectId, SessionId, TraceEvent, TraceKind,
    TracePayload,
};
use ade_project::gates::{self, FilesState, Progress, Report};
use ade_project::{Approvals, Gates};
use serde_json::json;
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinHandle;

use super::Live;
use super::asks::Answer;
use super::keeper::Told;
use super::turn::Turn;
use crate::agent::Agent;
use crate::describe::said_line;
use crate::server::Incoming;
use crate::visit::Visit;
use rows::{could_not_run, not_run_again, settled, still_failing};

const SUMMARY: usize = 120;
const FINISHED: &str = "Finished";
const FIXING: &str = "Fixing what the checks found";
const STOPPED: &str = "Checks stopped";
const ANSWERED_ELSEWHERE_WITHIN: Duration = Duration::from_secs(1);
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

#[derive(Clone)]
pub(crate) struct Checks {
    pub(crate) approvals: Approvals,
    pub(crate) shell: String,
    pub(crate) own: UnboundedSender<Incoming>,
}

impl Checks {
    pub(super) async fn approved(&self, project: ProjectId) -> Option<Gates> {
        let approvals = self.approvals.clone();
        let loaded = tokio::task::spawn_blocking(move || approvals.load(project));
        loaded.await.ok()?.ok()?
    }

    pub(super) fn tell_of_files(&self, session: SessionId, told: Told) {
        let _ = self.own.send(Incoming::Files { session, told });
    }

    pub(super) fn look_again(&self, session: SessionId, visit: Visit) {
        let own = self.own.clone();
        tokio::spawn(async move {
            tokio::time::sleep(ANSWERED_ELSEWHERE_WITHIN).await;
            let _ = own.send(Incoming::Abandoned {
                session,
                visit,
                expired: true,
            });
        });
    }

    fn start(
        &self,
        session: SessionId,
        run: u64,
        project: ProjectId,
        folder: PathBuf,
        memory: GateMemory,
    ) -> JoinHandle<()> {
        let Checks {
            approvals,
            shell,
            own,
        } = self.clone();
        tokio::spawn(async move {
            let tell = |step: Step| {
                let _ = own.send(Incoming::Checked { session, run, step });
            };
            let approved = tokio::task::spawn_blocking(move || approvals.load(project)).await;
            let plan = match approved {
                Ok(Ok(Some(plan))) if !plan.checks.is_empty() => plan,
                Ok(Err(error)) => {
                    tracing::warn!(%error, "the approved checks cannot be read");
                    return tell(Step::Nothing);
                }
                _ => return tell(Step::Nothing),
            };
            let before = FilesState::of(&folder).await;
            let known = before.map(|files| Passed {
                plan: plan.clone(),
                files,
            });
            if known.is_some() && known == memory.passed {
                return tell(Step::Unchanged(plan));
            }
            let ordered = plan.starting_with(&memory.failed);
            let report = gates::run(&shell, &folder, &ordered, |progress| {
                tell(Step::Progress(progress))
            })
            .await;
            let is_still = report.passed() && FilesState::of(&folder).await == before;
            let logs = memory.logs;
            let written = tokio::task::spawn_blocking(move || {
                let told = report.for_agent_keeping(logs.as_deref());
                (report, told)
            });
            let Ok((report, told)) = written.await else {
                return tell(Step::Nothing);
            };
            tell(Step::Done {
                report,
                told,
                passed: known.filter(|_| is_still),
                retries: plan.retries,
            });
        })
    }
}

pub(super) struct GateRun {
    visit: Visit,
    number: u64,
    answer: Option<Answer>,
    task: JoinHandle<()>,
    looked: TraceEvent,
    rows: HashMap<String, TraceEvent>,
    said: String,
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
            .unwrap_or_else(|| FINISHED.to_owned());
        let checkable = self.crew.line().is_none();
        let Some(project) = self.session.project_id.filter(|_| checkable) else {
            let _ = answer.send(None);
            if self.session.gate_status == GateStatus::Passed {
                self.session.gate_status = GateStatus::NotRun;
            }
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
                if let Some(mut run) = self.gate.take() {
                    release(&mut run, None);
                    self.session.gate_status = GateStatus::NotRun;
                    self.end_turn(run.said);
                }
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
                    .trace(TraceKind::GateCheck, format!("Checking {}", check.name))
                    .with_payload(TracePayload::Gate {
                        check: check.name.clone(),
                        command: check.run.clone(),
                        status: GateStatus::Running,
                        output: String::new(),
                    });
                bus.publish_trace(row.clone());
                if let Some(run) = self.gate.as_mut() {
                    run.rows.insert(check.name.clone(), row);
                }
                self.session.gate_status = GateStatus::Running;
                self.working(format!("Checking: {}", check.name));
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
                        self.session.activity = Some(run.said);
                        self.session.attention = Some(could_not_run(&report));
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
                    self.working(FIXING);
                } else {
                    release(&mut run, None);
                    self.turn = Turn::Over;
                    self.session.agent_status = AgentStatus::GateFailed;
                    self.session.activity = Some(run.said);
                    self.session.attention = Some(still_failing(&report, self.gate_tries));
                }
            }
        }
    }

    pub(super) fn checks_abandoned(&mut self, visit: &Visit, bus: &EventBus) {
        if self.gate.as_ref().is_some_and(|run| run.visit == *visit) {
            self.drop_checks(bus);
            self.end_turn(STOPPED);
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
