use std::path::PathBuf;

use ade_core::guard;
use ade_core::wish::Place;
use ade_core::{AgentStatus, EventBus, ModelChoice, OnThePhone, PermissionMode, TaskSession};
use ade_words::{Told, Tongue, said_in};

use super::trouble::known_to_both;
use super::{Live, MODE_GRACE};
use crate::agent::Agent;
use crate::event::Common;

fn learned(heard: &TaskSession, ours: &TaskSession) -> OnThePhone {
    let (heard, ours) = (&heard.phone, &ours.phone);
    OnThePhone {
        link: ours.link.clone(),
        wanted: ours.wanted.or(heard.wanted),
        seen_at: ours.seen_at.max(heard.seen_at),
        lost_at: ours.lost_at,
    }
}

impl Live {
    pub(super) fn place(&self) -> Place<'_> {
        let at = self.stands_at.as_deref();
        let real = self.real_root.as_ref().map(|(_, real)| real.as_path());
        let real = real.filter(|real| at.is_some_and(|at| at.starts_with(real)));
        Place {
            folder: Some(real.unwrap_or(&self.session.project_root)),
            at,
            own_branch: guard::own_branch(&self.session),
        }
    }

    fn stands(&mut self, at: Option<&PathBuf>) {
        self.stands_at = at.cloned();
        let root = &self.session.project_root;
        let is_elsewhere = at.is_some_and(|at| !at.starts_with(root));
        let is_known = self.real_root.as_ref().is_some_and(|(of, _)| of == root);
        if is_elsewhere && !is_known {
            let real = root.canonicalize().unwrap_or_else(|_| root.clone());
            self.real_root = Some((root.clone(), real));
        }
    }

    pub(super) fn absorb(&mut self, common: &Common) -> Option<Told> {
        self.stands(common.cwd.as_ref());
        if let Agent::Sub(id) = Agent::of(common) {
            self.crew.meet(&id, common.agent_type.as_deref());
            return None;
        }
        if !common.session_id.is_empty() {
            self.session.agent_session = Some(common.session_id.clone());
        }
        if let Some(transcript) = &common.transcript_path {
            self.session.transcript = Some(transcript.clone());
        }
        if let Some(model) = common.model.as_deref().filter(|model| self.is_news(model)) {
            self.session.model = Some(model.to_owned());
        }
        self.session.effort = common.effort.or(self.session.effort);
        if let Some(size) = common
            .context_window
            .and_then(|window| window.context_window_size)
            .filter(|size| *size > 0)
        {
            self.window = Some(size);
        }
        let mode = match common.permission_mode.as_deref() {
            Some("default" | "manual") => Some(PermissionMode::Default),
            Some("acceptEdits") => Some(PermissionMode::AcceptEdits),
            Some("plan") => Some(PermissionMode::Plan),
            Some("auto") => Some(PermissionMode::Auto),
            _ => None,
        };
        let mode = mode?;
        if self
            .asked_at
            .is_some_and(|asked| asked.elapsed() < MODE_GRACE)
        {
            return None;
        }
        self.asked_at = None;
        self.session.permission_mode = mode;
        self.session.agent_mode = Some(mode);
        let asked = self.asked_mode.take().filter(|asked| *asked != mode)?;
        let written = |mode: PermissionMode| said_in(Tongue::English, || mode.label().to_owned());
        Some(Told::InAnotherMode {
            now: written(mode),
            wanted: written(asked),
        })
    }

    fn is_news(&self, model: &str) -> bool {
        self.session.model.as_deref().is_none_or(|known| {
            ModelChoice::named(model)
                .is_some_and(|choice| ModelChoice::named(known) != Some(choice))
        })
    }

    fn is_put_to_rest_by(&self, heard: &TaskSession) -> bool {
        let ours = &self.session;
        let is_busy = matches!(
            ours.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        );
        is_busy && heard.agent_status == AgentStatus::Idle && heard.rested_at > ours.rested_at
    }

    fn says_how_it_stands(&mut self, bus: &EventBus) {
        self.session.touch();
        bus.publish_session(self.session.clone());
    }

    fn knows_more_than(&self, heard: &TaskSession) -> bool {
        let mut told = heard.clone();
        told.updated_at = self.session.updated_at;
        told != self.session
    }

    pub(super) fn learn(&mut self, heard: &TaskSession, bus: &EventBus) {
        let late = heard.updated_at < self.session.updated_at;
        let ends_or_begins_anew =
            heard.agent_status.is_ended() != self.session.agent_status.is_ended();
        if late && !ends_or_begins_anew {
            if self.knows_more_than(heard) {
                self.says_how_it_stands(bus);
            }
            return;
        }
        if heard.agent_status.is_ended() {
            self.drop_checks(bus);
        }
        let is_put_to_rest = self.is_put_to_rest_by(heard);
        if is_put_to_rest {
            self.leave(bus);
        }
        let mut merged = heard.clone();
        let ours = &self.session;
        let is_ended = heard.agent_status.is_ended() || ours.agent_status.is_ended();
        if !is_ended && !is_put_to_rest {
            merged.agent_status = ours.agent_status;
            merged.does_and_asks_as(ours);
        }
        merged.trouble = match is_put_to_rest {
            true => heard.trouble.clone(),
            false => known_to_both(heard, ours),
        };
        merged.agent_mode = ours.agent_mode;
        merged.heard_at = ours.heard_at;
        merged.rested_at = ours.rested_at.max(heard.rested_at);
        merged.cleared_at = ours.cleared_at.max(heard.cleared_at);
        merged.counts_from = ours.counts_from.max(heard.counts_from);
        merged.turn_started_at = ours.turn_started_at;
        merged.stopped_at = ours.stopped_at;
        merged.waits_for_subagents = ours.waits_for_subagents;
        merged.phone = learned(heard, ours);
        merged.goal_end = ours.goal_end.or(heard.goal_end);
        merged.commands_left_running = ours.commands_left_running;
        merged.gate_status = ours.gate_status;
        merged.strangers = ours.strangers.clone().or(merged.strangers);
        merged.guest = ours.guest.clone().or(merged.guest);
        merged.tasks.clone_from(&ours.tasks);
        if heard.branch.is_none() {
            merged.diff = ours.diff;
        } else if !ours.prompt.is_empty() {
            merged.agent_status = match merged.agent_status {
                AgentStatus::Idle if merged.diff.files > 0 => AgentStatus::ReadyForReview,
                AgentStatus::ReadyForReview if merged.diff.files == 0 => AgentStatus::Idle,
                kept => kept,
            };
        }
        merged.context = ours.context.or(heard.context);
        merged.plan = ours.plan.or(heard.plan);
        merged.model = match ours.agent_status.is_ended() {
            true => heard.model.clone().or_else(|| ours.model.clone()),
            false => ours.model.clone().or_else(|| heard.model.clone()),
        };
        merged.effort = heard.effort.or(ours.effort);
        merged.agent_session = ours
            .agent_session
            .clone()
            .or_else(|| heard.agent_session.clone());
        merged.transcript = ours.transcript.clone().or_else(|| heard.transcript.clone());
        if !ours.prompt.is_empty() {
            merged.prompt.clone_from(&ours.prompt);
            merged.title.clone_from(&ours.title);
        }
        let differs = late || merged != *heard;
        self.session = merged;
        if differs {
            self.says_how_it_stands(bus);
        }
    }
}
