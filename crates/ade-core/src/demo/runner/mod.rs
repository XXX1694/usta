mod requests;

use std::time::Duration;

use serde_json::json;
use tokio::time::sleep;

use super::DemoConfig;
use super::script::{CONTEXT_WINDOW, Job, Step, Track};
use crate::activity::{ActivityItem, ActivityState};
use crate::asked::Asked;
use crate::bus::{BusSubscription, EventBus};
use crate::project::Project;
use crate::session::{AgentStatus, GateStatus, Stage, TaskSession};
use crate::telemetry::{ContextUsage, PlanUsage, SessionTask, TaskState};
use crate::trace::{ToolStatus, TraceEvent, TraceKind, TracePayload};

const BASE_CONTEXT: u64 = 9_400;

pub(super) async fn run_track(
    bus: EventBus,
    config: DemoConfig,
    project: Project,
    track: &'static Track,
) {
    sleep(Duration::from_millis(track.start_after_millis)).await;
    let mut runner = Runner {
        inbox: bus.subscribe(),
        bus,
        config,
        session: TaskSession::new("", "", project.root.clone()),
        project,
        track,
        activity: None,
        touched: Vec::new(),
        role: None,
        denied: None,
    };
    for job in track.jobs.iter().cycle() {
        runner.run_job(job).await;
    }
}

struct Runner {
    bus: EventBus,
    inbox: BusSubscription,
    config: DemoConfig,
    project: Project,
    track: &'static Track,
    session: TaskSession,
    activity: Option<ActivityItem>,
    touched: Vec<&'static str>,
    role: Option<&'static str>,
    denied: Option<&'static str>,
}

impl Runner {
    async fn run_job(&mut self, job: &'static Job) {
        self.start(job);
        self.pause().await;
        for step in job.steps {
            self.play(step).await;
            self.pause().await;
        }
        self.close_activity(ActivityState::Done, None);
        self.note(TraceKind::Message, job.closing);
        self.session.agent_status = AgentStatus::ReadyForReview;
        self.session.activity = Some("Ready for review".to_owned());
        self.publish_session();
        sleep(self.config.review_hold).await;
        self.session.agent_status = AgentStatus::Done;
        self.publish_session();
        self.pause().await;
    }

    fn start(&mut self, job: &'static Job) {
        let mut session = TaskSession::new(job.title, job.prompt, self.project.root.clone())
            .with_project(self.project.id)
            .with_agent(self.track.agent)
            .with_model(self.track.model)
            .with_branch(job.branch)
            .with_agent_status(AgentStatus::Working)
            .with_tasks(job.tasks.iter().copied().map(SessionTask::new).collect());
        session.slot = self.track.slot;
        session.effort = self.track.effort;
        session.context = Some(ContextUsage {
            used_tokens: BASE_CONTEXT,
            window_tokens: CONTEXT_WINDOW,
        });
        session.plan = Some(PlanUsage {
            five_hour_percent: self.track.plan.0,
            weekly_percent: self.track.plan.1,
        });
        session.activity = Some("Reading the request".to_owned());
        self.session = session;
        self.activity = None;
        self.role = None;
        self.denied = None;
        self.touched.clear();
        self.publish_session();
        let prompt = TraceEvent::new(
            self.session.id,
            Stage::Direct,
            "You",
            TraceKind::Prompt,
            job.title,
        )
        .with_payload(TracePayload::Text {
            text: job.prompt.to_owned(),
        });
        self.bus.publish_trace(prompt.finished());
        self.note(TraceKind::Message, job.opening);
    }

    async fn play(&mut self, step: &'static Step) {
        match *step {
            Step::Begin { role, text } => self.begin(role, text),
            Step::End(text) => self.close_activity(ActivityState::Done, Some(text)),
            Step::Think(text) => self.note(TraceKind::Thought, text),
            Step::Say(text) => self.note(TraceKind::Message, text),
            Step::Tool {
                tool,
                target,
                output,
                millis,
                tokens,
            } => {
                let payload = |output: Option<&str>, status| TracePayload::Tool {
                    tool: tool.to_owned(),
                    input: json!({ "target": target }),
                    output: output.map(str::to_owned),
                    status,
                };
                let running = self
                    .raw(TraceKind::ToolCall, format!("{tool} {target}"))
                    .with_payload(payload(None, ToolStatus::Running));
                self.bus.publish_trace(running.clone());
                sleep(Duration::from_millis(millis)).await;
                let done = running.with_payload(payload(Some(output), ToolStatus::Completed));
                self.bus.publish_trace(done.finished());
                self.spend(tokens);
            }
            Step::Edit {
                path,
                added,
                removed,
                diff,
            } => self.edit(path, added, removed, diff),
            Step::Shell {
                command,
                output,
                exit_code,
                millis,
            } => {
                let payload = |exit_code, output: &str| TracePayload::Command {
                    command: command.to_owned(),
                    exit_code,
                    output: output.to_owned(),
                };
                if self.denied.take_if(|denied| *denied == command).is_some() {
                    return;
                }
                let running = self
                    .raw(TraceKind::Command, command)
                    .with_payload(payload(None, ""));
                self.bus.publish_trace(running.clone());
                sleep(Duration::from_millis(millis)).await;
                let done = running.with_payload(payload(Some(exit_code), output));
                self.bus.publish_trace(done.finished());
                self.spend(token_estimate(output) + 120);
            }
            Step::Gate {
                check,
                command,
                passed,
                verdict,
                output,
                millis,
            } => {
                self.gate(check, command, passed, verdict, output, millis)
                    .await;
            }
            Step::Ask {
                tool,
                detail,
                wait_millis,
            } => self.ask(tool, detail, None, wait_millis).await,
            Step::Review {
                tool,
                detail,
                kind,
                path,
                text,
                wait_millis,
            } => {
                let asked = Asked::new(kind, text).at(path);
                self.ask(tool, detail, Some(asked), wait_millis).await;
            }
            Step::Question {
                question,
                options,
                wait_millis,
            } => self.question(question, options, wait_millis).await,
            Step::Device {
                platform,
                action,
                detail,
            } => {
                let event = self
                    .raw(TraceKind::DeviceAction, format!("{action} · {detail}"))
                    .with_payload(TracePayload::Device {
                        platform: platform.to_owned(),
                        action: action.to_owned(),
                        detail: detail.to_owned(),
                        capture: None,
                    });
                self.bus.publish_trace(event.finished());
                self.spend(token_estimate(detail) + 60);
            }
            Step::TaskStart(index) => self.set_task(index, TaskState::InProgress),
            Step::TaskDone(index) => self.set_task(index, TaskState::Done),
        }
    }

    fn begin(&mut self, role: &'static str, text: &'static str) {
        self.close_activity(ActivityState::Done, None);
        let activity = ActivityItem::new(self.session.id, role, text);
        self.session.stage = stage_of(role);
        self.session.agent_status = AgentStatus::Working;
        self.session.activity = Some(activity.line());
        self.bus.publish_activity(activity.clone());
        self.activity = Some(activity);
        self.publish_session();
        self.announce(role);
    }

    fn announce(&mut self, role: &'static str) {
        if role == "Gate" || self.role == Some(role) {
            return;
        }
        self.role = Some(role);
        let started = self.raw(TraceKind::Subagent, format!("{role} started"));
        self.bus.publish_trace(started.finished());
    }

    fn close_activity(&mut self, state: ActivityState, text: Option<&str>) {
        let Some(mut activity) = self.activity.take() else {
            return;
        };
        if let Some(text) = text {
            activity.text = text.to_owned();
        }
        activity.set_state(state);
        self.session.activity = Some(activity.line());
        self.bus.publish_activity(activity);
        self.publish_session();
    }

    async fn gate(
        &mut self,
        check: &'static str,
        command: &'static str,
        passed: bool,
        verdict: &'static str,
        output: &'static str,
        millis: u64,
    ) {
        self.begin("Gate", command);
        self.session.gate_status = GateStatus::Running;
        self.publish_session();
        let payload = |status, output: &str| TracePayload::Gate {
            check: check.to_owned(),
            command: command.to_owned(),
            status,
            output: output.to_owned(),
        };
        let running = self
            .raw(TraceKind::GateCheck, command)
            .with_payload(payload(GateStatus::Running, ""));
        self.bus.publish_trace(running.clone());
        sleep(Duration::from_millis(millis)).await;
        let (status, state) = if passed {
            (GateStatus::Passed, ActivityState::Done)
        } else {
            (GateStatus::Failed, ActivityState::Failed)
        };
        let done = running.with_payload(payload(status, output));
        self.bus.publish_trace(done.finished());
        self.session.gate_status = status;
        if !passed {
            self.session.agent_status = AgentStatus::GateFailed;
        }
        self.close_activity(state, Some(verdict));
    }

    fn set_activity_state(&mut self, state: ActivityState) {
        if let Some(activity) = self.activity.as_mut() {
            activity.set_state(state);
            self.bus.publish_activity(activity.clone());
        }
    }

    fn edit(&mut self, path: &'static str, added: u32, removed: u32, diff: &str) {
        let name = path.rsplit('/').next().unwrap_or(path);
        let event = self
            .raw(
                TraceKind::FileEdit,
                format!("Edit {name} (+{added} −{removed})"),
            )
            .with_payload(TracePayload::FileEdit {
                path: path.to_owned(),
                added,
                removed,
                diff: diff.to_owned(),
            });
        self.bus.publish_trace(event.finished());
        if !self.touched.contains(&path) {
            self.touched.push(path);
        }
        self.session.diff.added += added;
        self.session.diff.removed += removed;
        self.session.diff.files = u32::try_from(self.touched.len()).unwrap_or(u32::MAX);
        self.spend(u64::from(added + removed) * 14);
    }

    fn note(&mut self, kind: TraceKind, text: &str) {
        let summary = text.lines().next().unwrap_or_default();
        let event = self.raw(kind, summary).with_payload(TracePayload::Text {
            text: text.to_owned(),
        });
        self.bus.publish_trace(event.finished());
        self.spend(token_estimate(text));
    }

    fn set_task(&mut self, index: usize, state: TaskState) {
        if let Some(task) = self.session.tasks.get_mut(index) {
            task.state = state;
            self.publish_session();
        }
    }

    fn spend(&mut self, tokens: u64) {
        if let Some(context) = self.session.context.as_mut() {
            context.used_tokens = (context.used_tokens + tokens).min(context.window_tokens);
        }
        self.publish_session();
    }

    fn raw(&self, kind: TraceKind, summary: impl Into<String>) -> TraceEvent {
        let agent = self
            .activity
            .as_ref()
            .map_or(self.track.agent.label(), |activity| activity.role.as_str());
        let event = TraceEvent::new(self.session.id, self.session.stage, agent, kind, summary);
        match &self.activity {
            Some(activity) => event.with_activity(activity.id),
            None => event,
        }
    }

    fn publish_session(&mut self) {
        self.session.touch();
        self.bus.publish_session(self.session.clone());
    }

    async fn pause(&mut self) {
        sleep(self.config.pace * self.track.pace_percent / 100).await;
        self.drain_inbox();
    }
}

fn stage_of(role: &str) -> Stage {
    match role {
        "Planner" => Stage::Planner,
        "Implementer" => Stage::Implementer,
        "Gate" => Stage::Gate,
        "Reviewer" => Stage::Reviewer,
        "QA" => Stage::Qa,
        _ => Stage::Direct,
    }
}

fn token_estimate(text: &str) -> u64 {
    u64::try_from(text.len() / 4).unwrap_or(u64::MAX).max(1)
}
