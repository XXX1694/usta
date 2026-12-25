use chrono::{DateTime, TimeDelta, Utc};

use super::beat::{Beat, Request, Role, event_id, project_id, session_id};
use super::cast;
use super::moves::{Shown, seconds_of, shown};
use crate::asked::Asked;
use crate::bus::BusEvent;
use crate::demo::script::{CONTEXT_WINDOW, Step};
use crate::fact::{Fact, Line};
use crate::ids::{EventId, SessionId};
use crate::session::{DiffStat, GateStatus, Stage, TaskSession};
use crate::telemetry::{ContextUsage, PlanUsage, SessionTask, TaskState};
use crate::trace::{PermissionDecision, QuestionAnswer, TraceEvent, TraceKind, TracePayload};
use crate::wish;

const PERSON: &str = "You";
pub(super) const BETWEEN: i64 = 2;
const A_BREATH: TimeDelta = TimeDelta::milliseconds(1);

#[derive(Clone)]
pub(super) struct Member {
    pub(super) launch: EventId,
    pub(super) agent: String,
    pub(super) name: Option<&'static str>,
    pub(super) running: Option<(TraceEvent, &'static Step)>,
}

pub(super) struct Teller {
    key: u32,
    pub(super) main: &'static str,
    pub(super) session: TaskSession,
    pub(super) at: DateTime<Utc>,
    pub(super) now: DateTime<Utc>,
    is_live: bool,
    told: u32,
    pub(super) duty: Option<Member>,
    pub(super) own: Option<(TraceEvent, &'static Step)>,
    pub(super) open: Option<TraceEvent>,
    pub(super) crew: Vec<Member>,
    pub(super) hired: Vec<(EventId, String)>,
    touched: Vec<&'static str>,
    traces: Vec<BusEvent>,
}

impl Teller {
    pub(super) fn telling(role: &'static Role, now: DateTime<Utc>) -> Self {
        let mut teller = Self {
            key: role.key,
            main: role.agent.label(),
            session: opened(role, now),
            at: now - TimeDelta::seconds(i64::from(role.began)),
            now,
            is_live: false,
            told: 0,
            duty: None,
            own: None,
            open: None,
            crew: Vec::new(),
            hired: Vec::new(),
            touched: Vec::new(),
            traces: Vec::new(),
        };
        let latest = role
            .beats
            .iter()
            .rposition(|beat| matches!(beat, Beat::Prompt(_)));
        let turned = now - TimeDelta::seconds(i64::from(role.turn));
        for (place, beat) in role.beats.iter().enumerate() {
            if Some(place) == latest && role.turn > 0 {
                teller.at = teller.at.max(turned);
            }
            teller.tell(beat);
        }
        teller.session.gate_status = role.gate;
        teller.session.updated_at = now - TimeDelta::seconds(i64::from(role.heard));
        teller
    }

    pub(super) fn session_id(&self) -> SessionId {
        self.session.id
    }

    pub(super) fn take_events(&mut self) -> Vec<BusEvent> {
        let mut events = vec![BusEvent::Session(self.session.clone().into())];
        events.append(&mut self.traces);
        events
    }

    pub(super) fn wake(&mut self, now: DateTime<Utc>) {
        self.at = if self.is_live { self.at.max(now) } else { now };
        self.is_live = true;
        self.now = now;
        self.session.updated_at = now;
        self.session.heard_at = Some(now);
    }

    fn tell(&mut self, beat: &'static Beat) {
        match beat {
            Beat::Prompt(text) => self.prompt(text),
            Beat::Play(steps) => {
                for step in *steps {
                    self.play(step);
                }
            }
            Beat::Crew(helpers) => self.send(helpers),
            Beat::Acts(acts) => self.act(acts),
            Beat::Request(request) => {
                let author = self.duty.clone();
                self.request(request, author.as_ref());
            }
            Beat::Question {
                question,
                options,
                about,
            } => self.question(question, (options, about), None),
            Beat::Retold(role) => {
                for beat in role.beats.iter().filter(|beat| beat.is_over()) {
                    self.tell(beat);
                }
                self.pass(BETWEEN);
            }
            Beat::Doing(step) => {
                if let Some(event) = self.drawn(step, None, false) {
                    self.show(event.clone());
                    self.own = Some((event, *step));
                }
            }
        }
    }

    pub(super) fn prompt(&mut self, text: &str) {
        let title = text.lines().next().unwrap_or_default().to_owned();
        let event = self
            .event(PERSON, TraceKind::Prompt, title)
            .with_payload(TracePayload::Text {
                text: text.to_owned(),
            });
        self.publish(event, 1);
        self.pass(BETWEEN);
    }

    pub(super) fn say(&mut self, text: &str) {
        let event = self
            .event(self.main, TraceKind::Message, text)
            .with_payload(TracePayload::Text {
                text: text.to_owned(),
            });
        self.publish(event, 1);
    }

    pub(super) fn play(&mut self, step: &'static Step) {
        match step {
            Step::Begin { role, text } => self.begin(role, text),
            Step::End(text) => self.end(Some(text)),
            Step::TaskStart(index) => self.task(*index, TaskState::InProgress),
            Step::TaskDone(index) => self.task(*index, TaskState::Done),
            Step::Together(parts) => {
                for part in *parts {
                    let launch = self.launch(part.role, part.text);
                    let agent = part.role.to_lowercase();
                    for step in part.steps {
                        self.step(step, Some((launch, &agent)));
                    }
                    self.report(launch, &agent, part.report);
                }
            }
            Step::Ask { tool, detail, .. } | Step::Review { tool, detail, .. } => {
                let request = TracePayload::Permission {
                    request_id: format!("{tool}:{detail}"),
                    tool: (*tool).to_owned(),
                    detail: (*detail).to_owned(),
                    asked: None,
                    decision: Some(PermissionDecision::AllowOnce),
                };
                let author = self.duty.clone();
                let event = self.asked_by(author.as_ref(), TraceKind::Permission, *detail);
                self.publish(event.with_payload(request), BETWEEN);
            }
            Step::Question {
                question, options, ..
            } => {
                let first = QuestionAnswer::Chosen { index: 0 };
                self.question(question, (options, &[]), Some(first));
            }
            step => {
                let author = self.duty.clone();
                let by = author.as_ref();
                self.step(step, by.map(|by| (by.launch, by.agent.as_str())));
            }
        }
    }

    pub(super) fn step(&mut self, step: &'static Step, by: Option<(EventId, &str)>) {
        if let Step::TaskStart(_) | Step::TaskDone(_) = step {
            return self.play(step);
        }
        let Some(event) = self.drawn(step, by, true) else {
            return;
        };
        self.count(step);
        self.publish(event, seconds_of(step));
        self.pass(BETWEEN);
    }

    pub(super) fn drawn(
        &mut self,
        step: &'static Step,
        by: Option<(EventId, &str)>,
        done: bool,
    ) -> Option<TraceEvent> {
        let Shown {
            kind,
            summary,
            payload,
        } = shown(step, done)?;
        let agent = by.map_or(self.main, |(_, agent)| agent).to_owned();
        let mut event = self.event(&agent, kind, summary).with_payload(payload);
        event.parent_id = by.map(|(launch, _)| launch);
        event.agent_id = by.and_then(|(launch, _)| self.name_of(launch));
        Some(event)
    }

    pub(super) fn count(&mut self, step: &'static Step) {
        match step {
            Step::Edit {
                path,
                added,
                removed,
                ..
            } => {
                if !self.touched.contains(path) {
                    self.touched.push(path);
                }
                let files = u32::try_from(self.touched.len()).unwrap_or(u32::MAX);
                let diff = self.session.diff;
                self.session.diff = DiffStat {
                    added: diff.added + added,
                    removed: diff.removed + removed,
                    files,
                };
            }
            Step::Gate { passed, .. } => {
                self.session.gate_status = if *passed {
                    GateStatus::Passed
                } else {
                    GateStatus::Failed
                };
            }
            _ => {}
        }
    }

    fn asked_by(
        &mut self,
        author: Option<&Member>,
        kind: TraceKind,
        summary: impl Into<Line>,
    ) -> TraceEvent {
        let agent = author.map_or(self.main, |author| author.agent.as_str());
        let agent = agent.to_owned();
        let mut event = self.event(&agent, kind, summary);
        event.parent_id = author.map(|author| author.launch);
        event.agent_id = author.and_then(|author| self.name_of(author.launch));
        event
    }

    pub(super) fn request(&mut self, request: &Request, author: Option<&Member>) {
        let mut asked = Asked::new(request.kind, request.text.trim_end());
        asked.path = request.path.map(str::to_owned);
        asked.always = vec![request.always.to_owned()];
        asked.lasting = quoted(request.always);
        if request.tool == "Bash" {
            let wish = wish::of(request.text);
            if self.session.attention.is_some() {
                self.session.asks_for(Fact::Wants(wish.clone()));
            }
            asked.wish = Some(wish);
        }
        let event = self
            .asked_by(author, TraceKind::Permission, request.detail)
            .with_payload(TracePayload::Permission {
                request_id: format!("{}:{}", request.tool, request.detail),
                tool: request.tool.to_owned(),
                detail: request.detail.to_owned(),
                asked: Some(asked),
                decision: None,
            });
        self.open = Some(event.clone());
        self.show(event);
    }

    pub(super) fn question(
        &mut self,
        question: &str,
        (options, about): (&[&str], &[&str]),
        answer: Option<QuestionAnswer>,
    ) {
        let payload = TracePayload::Question {
            request_id: format!("question:{question}"),
            question: question.to_owned(),
            options: options.iter().map(|option| (*option).to_owned()).collect(),
            answer,
            about: about.iter().map(|about| (*about).to_owned()).collect(),
        };
        let event = self
            .event(self.main, TraceKind::Question, question)
            .with_payload(payload);
        match answer {
            Some(_) => self.publish(event, BETWEEN),
            None => {
                self.open = Some(event.clone());
                self.show(event);
            }
        }
    }

    fn task(&mut self, index: usize, state: TaskState) {
        if let Some(task) = self.session.tasks.get_mut(index) {
            task.state = state;
        }
    }

    pub(super) fn event(
        &mut self,
        agent: &str,
        kind: TraceKind,
        summary: impl Into<Line>,
    ) -> TraceEvent {
        self.told += 1;
        TraceEvent::new(self.session.id, Stage::Direct, agent, kind, summary)
            .with_id(event_id(self.key, self.told))
            .with_timestamps(self.at, None)
    }

    pub(super) fn publish(&mut self, mut event: TraceEvent, seconds: i64) {
        event.finished_at = Some(self.at + TimeDelta::seconds(seconds));
        self.pass(seconds);
        self.traces.push(BusEvent::Trace(event.into()));
    }

    pub(super) fn show(&mut self, event: TraceEvent) {
        self.traces.push(BusEvent::Trace(event.into()));
    }

    pub(super) fn pass(&mut self, seconds: i64) {
        let whole = TimeDelta::seconds(seconds);
        self.at += if self.is_live { A_BREATH } else { whole };
    }
}

fn opened(role: &Role, now: DateTime<Utc>) -> TaskSession {
    let project = cast::PROJECTS[role.project].0;
    let folder = match role.slot {
        Some(slot) => format!("~/demo/.worktrees/{}/{slot}-{}", project.name, role.key),
        None => format!("~/demo/{}", project.name),
    };
    let index = u32::try_from(role.project).unwrap_or(0);
    let began = now - TimeDelta::seconds(i64::from(role.began));
    let mut session = TaskSession::new(role.title, role.prompt, folder)
        .with_id(session_id(role.key))
        .with_project(project_id(index))
        .with_agent(role.agent)
        .with_model(role.model)
        .with_branch(role.branch)
        .with_agent_status(role.status)
        .with_permission_mode(role.mode)
        .with_diff(role.diff)
        .orchestrating(role.orchestrates)
        .with_tasks(role.tasks.iter().copied().map(SessionTask::new).collect())
        .with_timestamps(began, now);
    session.slot = role.slot;
    session.effort = role.effort;
    if let Some(activity) = role.activity {
        let turned = now - TimeDelta::seconds(i64::from(role.turn));
        session.goes_back_to(Line::recalled(activity), turned);
        session.turn_started_at = Some(turned);
    }
    if let Some(attention) = role.attention {
        session.asks_for(Line::recalled(attention));
    }
    session.agent_mode = Some(role.mode);
    session.heard_at = Some(now - TimeDelta::seconds(i64::from(role.heard)));
    session.context = (role.context > 0).then_some(ContextUsage {
        used_tokens: role.context,
        window_tokens: CONTEXT_WINDOW,
    });
    session.plan = role.plan.map(|(five_hour, weekly)| PlanUsage {
        five_hour_percent: Some(five_hour),
        weekly_percent: Some(weekly),
        ..PlanUsage::default()
    });
    session
}

fn quoted(rule: &str) -> Option<String> {
    let (_, said) = rule.split_once("start with \"")?;
    let (short, reach) = said.split_once("\" without asking ")?;
    Some(format!("\"{short} …\" {reach}"))
}
