use std::time::Duration;

use serde_json::json;

use super::script::Beat;
use super::{DemoPlayer, ORCHESTRATOR, token_estimate};
use crate::handoff::HandoffPacket;
use crate::session::{AgentStatus, GateStatus, Stage};
use crate::trace::{ToolStatus, TraceKind, TracePayload};

impl DemoPlayer {
    pub(super) async fn play(&mut self, beat: &Beat) -> bool {
        match *beat {
            Beat::Enter(stage) => self.enter(stage),
            Beat::Thought { agent, text } => {
                self.emit_text(agent, TraceKind::Thought, text);
                self.add_usage(agent, token_estimate(text));
            }
            Beat::Message { agent, text } => {
                self.emit_text(agent, TraceKind::Message, text);
                self.add_usage(agent, token_estimate(text));
            }
            Beat::Tool {
                agent,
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
                    .event(agent, TraceKind::ToolCall, format!("{tool} {target}"))
                    .with_payload(payload(None, ToolStatus::Running));
                self.bus.publish_trace(running.clone());
                if !self.wait(Duration::from_millis(millis)).await {
                    return false;
                }
                let done = running.with_payload(payload(Some(output), ToolStatus::Completed));
                self.bus.publish_trace(done.finished());
                self.add_usage(agent, tokens);
            }
            Beat::Edit {
                agent,
                path,
                added,
                removed,
                diff,
            } => self.edit(agent, path, added, removed, diff),
            Beat::Shell {
                agent,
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
                let running = self
                    .event(agent, TraceKind::Command, command)
                    .with_payload(payload(None, ""));
                self.bus.publish_trace(running.clone());
                if !self.wait(Duration::from_millis(millis)).await {
                    return false;
                }
                let done = running.with_payload(payload(Some(exit_code), output));
                self.bus.publish_trace(done.finished());
            }
            Beat::Gate {
                check,
                command,
                passed,
                output,
                millis,
            } => {
                let payload = |status, output: &str| TracePayload::Gate {
                    check: check.to_owned(),
                    command: command.to_owned(),
                    status,
                    output: output.to_owned(),
                };
                let running = self
                    .event("Gate", TraceKind::GateCheck, command)
                    .with_payload(payload(GateStatus::Running, ""));
                self.bus.publish_trace(running.clone());
                if !self.wait(Duration::from_millis(millis)).await {
                    return false;
                }
                let (status, verdict) = if passed {
                    (GateStatus::Passed, "passed")
                } else {
                    (GateStatus::Failed, "failed")
                };
                let done = running
                    .with_summary(format!("{command} — {verdict}"))
                    .with_payload(payload(status, output));
                self.bus.publish_trace(done.finished());
                if !passed {
                    self.session.gate_status = GateStatus::Failed;
                    self.session.agent_status = AgentStatus::GateFailed;
                    self.publish_session();
                }
            }
            Beat::Device { action, detail } => {
                let summary = if action == "tap" {
                    format!("AXe tap \"{detail}\"")
                } else {
                    format!("AXe {action}")
                };
                let event = self
                    .event("QA", TraceKind::DeviceAction, summary)
                    .with_payload(TracePayload::Device {
                        platform: "ios".to_owned(),
                        action: action.to_owned(),
                        detail: detail.to_owned(),
                    });
                self.bus.publish_trace(event.finished());
            }
            Beat::Handoff { to, note } => self.handoff(to, note),
        }
        true
    }

    fn enter(&mut self, stage: Stage) {
        let from = self.session.stage;
        if from == Stage::Gate && self.session.gate_status == GateStatus::Running {
            self.session.gate_status = GateStatus::Passed;
        }
        self.session.stage = stage;
        self.session.agent_status = AgentStatus::Working;
        if stage == Stage::Gate {
            self.session.gate_status = GateStatus::Running;
        }
        self.publish_session();
        let summary = if from == stage {
            format!("{} started", stage.label())
        } else {
            format!("{} → {}", from.label(), stage.label())
        };
        let event = self
            .event(ORCHESTRATOR, TraceKind::StageTransition, summary)
            .with_payload(TracePayload::Transition { from, to: stage });
        self.bus.publish_trace(event.finished());
    }

    fn edit(
        &mut self,
        agent: &'static str,
        path: &'static str,
        added: u32,
        removed: u32,
        diff: &str,
    ) {
        let name = path.rsplit('/').next().unwrap_or(path);
        let event = self
            .event(
                agent,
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
        self.publish_session();
    }

    fn handoff(&mut self, to: Stage, note: &str) {
        let packet = HandoffPacket::new(
            self.session.id,
            self.session.stage,
            to,
            self.session.prompt.clone(),
        )
        .with_notes(note);
        let event = self
            .event(
                ORCHESTRATOR,
                TraceKind::Handoff,
                format!("Handoff → {}: {note}", to.label()),
            )
            .with_payload(TracePayload::Handoff {
                handoff_id: packet.id,
            });
        self.bus.publish_handoff(packet);
        self.bus.publish_trace(event.finished());
    }
}
