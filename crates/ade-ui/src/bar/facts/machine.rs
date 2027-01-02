use ade_core::{AgentKind, PlanUsage, time};
use chrono::{DateTime, Utc};
use gpui_kit::{App, Entity};

use super::session_of_the_line;
use crate::cockpit::{CenterView, Cockpit, HomeKey};
use crate::fault::Fault;
use crate::home;
use crate::panel::ServicesView;
use crate::queue::{self, Head, Stands};
use crate::trouble;

const WHOLE: u8 = 100;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Agents {
    pub working: Vec<String>,
    pub waiting: Vec<String>,
    pub waits_out_of_sight: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    pub five_hours: Option<Limit>,
    pub week: Option<Limit>,
    pub is_beside_a_guest: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit {
    pub percent: u8,
    pub resets: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Queue {
    pub tasks: usize,
    pub goes: Goes,
    pub told: String,
    pub next: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Goes {
    On,
    Paused,
    Until(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Services {
    pub up: usize,
    pub all: usize,
    pub down: Vec<String>,
    pub is_trouble: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InTheWay {
    App(Box<Fault>),
    Offline,
}

impl Limit {
    fn of(percent: Option<u8>, resets: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Option<Self> {
        let is_past = resets.is_some_and(|at| at <= now);
        let ahead = resets.filter(|at| *at > now);
        Some(Self {
            percent: percent.map(|percent| if is_past { 0 } else { percent.min(WHOLE) })?,
            resets: ahead.map(|at| trouble::reset_time(at, now)),
        })
    }
}

impl Limits {
    pub(super) fn of(plan: PlanUsage, cockpit: &Cockpit, now: DateTime<Utc>) -> Self {
        let shown = cockpit
            .shown_session()
            .filter(|_| cockpit.view() == CenterView::Session);
        let shown = shown.and_then(|id| cockpit.state().session(id));
        Self {
            is_beside_a_guest: shown.is_some_and(|session| session.agent != AgentKind::Claude),
            five_hours: Limit::of(plan.five_hour_percent, plan.five_hour_resets_at, now),
            week: Limit::of(plan.weekly_percent, plan.weekly_resets_at, now),
        }
    }
}

impl Limits {
    pub const NEARLY: u8 = 80;

    pub fn is_nearly_spent(&self) -> bool {
        let both = [&self.five_hours, &self.week];
        let mut both = both.into_iter().flatten();
        both.any(|limit| limit.percent >= Self::NEARLY)
    }
}

impl Agents {
    pub(super) fn beside_the_strip(cockpit: &Cockpit) -> Self {
        Self {
            waiting: Vec::new(),
            waits_out_of_sight: false,
            ..Self::of(cockpit)
        }
    }

    pub(super) fn of(cockpit: &Cockpit) -> Self {
        let (state, shown) = (cockpit.state(), cockpit.shown_session());
        let mut agents = Self::default();
        for session in state.on_home() {
            let name = session.shown_title().to_owned();
            match state.section_of(session) {
                HomeKey::NeedsYou => {
                    agents.waiting.push(name);
                    agents.waits_out_of_sight |= shown != Some(session.id);
                }
                HomeKey::Working => agents.working.push(name),
                _ => {}
            }
        }
        agents
    }
}

impl Queue {
    pub(super) fn of(cockpit: &Cockpit) -> Option<Self> {
        let (queued, now) = (cockpit.state().queue(), time::now());
        let tasks = home::in_the_queue(cockpit);
        let head = Head::of(queued, cockpit.state().plan(), now);
        let clock = |at: DateTime<Utc>| trouble::reset_time(at, now);
        let next = queued.next().and_then(|id| queued.task(id));
        (tasks > 0).then(|| Self {
            tasks,
            goes: match &head.stands {
                Stands::HostWasDown | Stands::Trouble(_) | Stands::Paused { .. } => Goes::Paused,
                Stands::Limit(Some(at)) | Stands::Reserve(Some(at)) => Goes::Until(clock(*at)),
                _ => Goes::On,
            },
            told: head.told(now),
            next: next.map(|task| queue::name(task)),
        })
    }
}

impl Services {
    pub(super) fn of(view: &Entity<ServicesView>, cockpit: &Cockpit, cx: &App) -> Option<Self> {
        let session = cockpit.state().session(session_of_the_line(cockpit)?)?;
        let view = view.read(cx);
        if !view.is_watching_over(session.project_id?) {
            return None;
        }
        let services = view.services();
        let wanted = services.iter().filter(|it| it.is_made || !it.is_on_demand);
        let wanted: Vec<_> = wanted.filter(|it| it.copy.is_none()).collect();
        let down = wanted.iter().filter(|it| !it.condition.is_up());
        let down: Vec<String> = down.map(|it| it.name.clone()).collect();
        (!wanted.is_empty()).then(|| Self {
            up: wanted.len() - down.len(),
            all: wanted.len(),
            is_trouble: wanted.iter().any(|it| it.condition.is_trouble()),
            down,
        })
    }
}

impl InTheWay {
    pub(super) fn of(cockpit: &Cockpit, cx: &App) -> Option<Self> {
        let of_the_app = cockpit.fault_of_the_app(cx);
        let of_the_app = of_the_app.map(|fault| Self::App(Box::new(fault)));
        of_the_app.or_else(|| cockpit.is_offline().then_some(Self::Offline))
    }
}
