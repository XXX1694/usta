use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_bridge::broke::{
    BrokeNews, Finding, Quest, Survey, clears_what_was_left, is_worth_seeking,
};
use ade_core::broke::Answer;
use ade_core::{AgentStatus, EventId, GateStatus, SessionId, TraceEvent, TracePayload};
use ade_git::{Checkpoints, FileDiff, GitError};
use ade_project::Check;
use gpui_kit::{AppContext as _, Context, Task};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::sync::watch;

use super::Cockpit;
use super::docker::FindsDocker;
use crate::closed::Part;
use crate::motion::now;

const APART: &str = "apart";
const FEWEST_STATES: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub enum Hunt {
    Offered,
    Copies,
    Runs {
        at: usize,
        from: usize,
        run: usize,
        about: usize,
        since: Instant,
    },
    Over(Finding),
}

#[derive(Clone, Debug)]
pub struct Hunted {
    pub red: EventId,
    pub check: String,
    pub took: Option<Duration>,
    pub survey: Survey,
    pub answers: Vec<Option<Answer>>,
    pub hunt: Hunt,
    stop: Option<watch::Sender<bool>>,
}

#[derive(Default)]
pub(super) struct Hunts {
    known: HashMap<SessionId, Hunted>,
    asked: HashMap<SessionId, EventId>,
    is_staged: bool,
}

impl Hunts {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.known.remove(&session);
        self.asked.remove(&session);
    }
}

impl Hunted {
    pub fn is_on(&self) -> bool {
        matches!(self.hunt, Hunt::Copies | Hunt::Runs { .. })
    }

    fn hears(&mut self, news: BrokeNews, at: Instant) {
        match news {
            BrokeNews::Prepares => self.hunt = Hunt::Copies,
            BrokeNews::Stands(survey) => {
                self.answers = vec![None; survey.states.len()];
                self.survey = survey;
            }
            BrokeNews::Runs {
                at: state,
                done,
                about,
            } => {
                let from = match self.hunt {
                    Hunt::Runs { at, .. } => at,
                    _ => state,
                };
                self.hunt = Hunt::Runs {
                    at: state,
                    from,
                    run: done + 1,
                    about,
                    since: at,
                };
            }
            BrokeNews::Heard { at, answer } => {
                if let Some(known) = self.answers.get_mut(at) {
                    *known = Some(answer);
                }
            }
            BrokeNews::Over(Finding::Stopped) => {
                self.answers.fill(None);
                self.hunt = Hunt::Offered;
            }
            BrokeNews::Over(finding) => self.hunt = Hunt::Over(finding),
        }
    }
}

fn on_its_own(
    quest: Quest,
    finds: FindsDocker,
    stop: watch::Receiver<bool>,
) -> UnboundedReceiver<BrokeNews> {
    let (tell, told) = unbounded_channel();
    let begun = std::thread::Builder::new()
        .name("usta-broke".to_owned())
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            match runtime {
                Ok(runtime) => runtime.block_on(quest.beside(finds()).seek(stop, tell)),
                Err(error) => {
                    let _ = tell.send(BrokeNews::Over(Finding::Trouble(error.to_string())));
                }
            }
        });
    if begun.is_err() {
        tracing::warn!("the search for a broken check has no thread");
    }
    told
}

fn is_of(check: &Check, event: &TraceEvent) -> bool {
    matches!(&event.payload, TracePayload::Gate { check: name, command, .. }
        if *name == check.name && *command == check.run)
}

impl Cockpit {
    pub fn hunted(&self, session: SessionId) -> Option<&Hunted> {
        self.hunts.known.get(&session)
    }

    fn apart_home(&self) -> Option<PathBuf> {
        Some(self.worktrees_home()?.parent()?.join(APART))
    }

    pub(crate) fn clears_old_copies(&self, cx: &Context<Self>) {
        if let Some(home) = self.apart_home() {
            cx.background_spawn(async move { clears_what_was_left(&home) })
                .detach();
        }
    }

    fn red_check(&self, session: SessionId) -> Option<(&Check, &Arc<TraceEvent>)> {
        let known = self.state.session(session)?;
        if known.gate_status != GateStatus::Failed {
            return None;
        }
        let timeline = self.state.timeline(session)?;
        let mut approved = self.approved_checks(known.project_id?).iter();
        approved.find_map(|check| {
            let last = timeline.checks().rfind(|event| is_of(check, event))?;
            Some((check, last)).filter(|(_, last)| fell(last))
        })
    }

    fn quest(&self, session: SessionId, cx: &Context<Self>) -> Option<Quest> {
        let (check, red) = self.red_check(session)?;
        let known = self.state.session(session)?;
        let timeline = self.state.timeline(session)?;
        let project = self.setup(known.project_id?)?;
        let approved = project.approved.as_ref()?;
        let TracePayload::Gate { output, ended, .. } = &red.payload else {
            return None;
        };
        let records = timeline.checks().filter(|event| is_of(check, event));
        let records = records.filter_map(|event| {
            let TracePayload::Gate { status, .. } = &event.payload else {
                return None;
            };
            let passed = match status {
                GateStatus::Passed => true,
                GateStatus::Failed => false,
                GateStatus::NotRun | GateStatus::Running => return None,
            };
            Some((event.finished_at?, passed))
        });
        Some(Quest {
            session,
            folder: known.project_root.clone(),
            home: self.apart_home()?,
            shell: self.terminals.read(cx).shell().to_owned(),
            check: check.clone(),
            seconds: approved.timeout_seconds,
            output: output.clone(),
            ended: ended.clone(),
            records: records.collect(),
            is_shared: self.shares_its_folder(session),
            docker: None,
        })
    }

    pub(crate) fn asks_when_it_broke(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if !Part::Broke.is_open() || self.hunts.is_staged {
            return;
        }
        let is_on = self.hunted(session).is_some_and(Hunted::is_on);
        let works = self.state.session(session).is_none_or(|known| {
            matches!(
                known.agent_status,
                AgentStatus::Working | AgentStatus::NeedsYou
            )
        });
        if is_on || works {
            return;
        }
        let Some(red) = self.red_check(session).map(|(_, red)| red.id) else {
            let was_known = self.hunts.known.contains_key(&session);
            let is_green = self
                .state
                .session(session)
                .is_none_or(|known| known.gate_status == GateStatus::Passed);
            if was_known && is_green {
                self.hunts.forget(session);
                cx.notify();
            }
            return;
        };
        if self.hunts.asked.insert(session, red) == Some(red) {
            return;
        }
        let Some(quest) = self.quest(session, cx) else {
            return;
        };
        let took = self.took(session, red);
        let check = quest.check.name.clone();
        let finds = self.finds_docker();
        let surveyed = cx.background_spawn(async move { quest.beside(finds()).survey() });
        cx.spawn(async move |this, cx| {
            let survey = match surveyed.await {
                Ok(survey) => survey,
                Err(error) => {
                    tracing::debug!(kind = %error.in_short(), "no search for a broken check here");
                    return;
                }
            };
            this.update(cx, |this, cx| {
                if survey.states.len() < FEWEST_STATES {
                    this.hunts.known.remove(&session);
                    return cx.notify();
                }
                let hunted = Hunted {
                    red,
                    check,
                    took,
                    answers: vec![None; survey.states.len()],
                    survey,
                    hunt: Hunt::Offered,
                    stop: None,
                };
                this.hunts.known.insert(session, hunted);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn took(&self, session: SessionId, red: EventId) -> Option<Duration> {
        let event = self.state.timeline(session)?.event(red)?;
        (event.finished_at? - event.started_at).to_std().ok()
    }

    pub fn begins_the_hunt(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let Some(quest) = self.quest(session, cx) else {
            return;
        };
        let finds = self.finds_docker();
        let (stop, stopped) = watch::channel(false);
        let Some(hunted) = self.hunts.known.get_mut(&session) else {
            return;
        };
        if hunted.is_on() {
            return;
        }
        hunted.answers.fill(None);
        hunted.hunt = Hunt::Copies;
        hunted.stop = Some(stop);
        let mut told = on_its_own(quest, finds, stopped);
        cx.notify();
        cx.spawn(async move |this, cx| {
            while let Some(news) = told.recv().await {
                let heard = this.update(cx, |this, cx| this.hears_of(session, news, cx));
                if heard.is_err() {
                    return;
                }
            }
            this.update(cx, |this, cx| {
                let left = this.hunts.known.get_mut(&session);
                if let Some(left) = left.filter(|left| left.is_on()) {
                    left.hunt = Hunt::Offered;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn hears_of(&mut self, session: SessionId, news: BrokeNews, cx: &mut Context<Self>) {
        let at = now(cx);
        if let Some(hunted) = self.hunts.known.get_mut(&session) {
            hunted.hears(news, at);
            cx.notify();
        }
    }

    pub fn calls_the_hunt_off(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let hunted = self.hunts.known.get_mut(&session);
        if let Some(stop) = hunted.and_then(|hunted| hunted.stop.take()) {
            let _ = stop.send(true);
            cx.notify();
        }
    }

    pub fn puts_the_finding_away(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if let Some(hunted) = self.hunts.known.get_mut(&session) {
            hunted.answers.fill(None);
            hunted.hunt = Hunt::Offered;
            cx.notify();
        }
    }

    pub fn stages_the_hunt(&mut self, session: SessionId, all: Vec<BrokeNews>, at: Instant) {
        let red = self.state.timeline(session).and_then(|timeline| {
            let last = timeline.checks().rfind(|event| fell(event))?;
            Some((last.id, last.payload.clone()))
        });
        let Some((red, TracePayload::Gate { check, .. })) = red else {
            return;
        };
        let mut hunted = Hunted {
            red,
            check,
            took: self.took(session, red),
            survey: Survey {
                states: Vec::new(),
                about_runs: 0,
                bases: Vec::new(),
            },
            answers: Vec::new(),
            hunt: Hunt::Offered,
            stop: None,
        };
        for news in all {
            hunted.hears(news, at);
        }
        self.hunts.is_staged = true;
        self.hunts.known.insert(session, hunted);
    }

    pub fn edits_between(
        &self,
        session: SessionId,
        (from, to): (String, String),
        cx: &Context<Self>,
    ) -> Task<Result<Vec<FileDiff>, GitError>> {
        let folder = self.state.session(session);
        let folder = folder.map(|known| known.project_root.clone());
        cx.background_spawn(async move {
            let folder = folder.ok_or_else(|| GitError::InvalidName(session.to_string()))?;
            Checkpoints::of(&folder, &session.to_string())?.edits_between(&from, &to)
        })
    }
}

fn fell(event: &TraceEvent) -> bool {
    matches!(&event.payload, TracePayload::Gate { status: GateStatus::Failed, ended, .. }
        if is_worth_seeking(ended.as_ref()))
}
