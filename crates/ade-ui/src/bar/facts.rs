use ade_core::{DiffStat, PlanUsage, SessionId, time};
use chrono::{DateTime, Utc};
use gpui_kit::{App, Entity};

use crate::cockpit::{Cockpit, GitView, HomeKey};
use crate::release::{self, Offered};
use crate::{about, trouble};

const WHOLE: u8 = 100;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub chat: Option<Chat>,
    pub agents: Agents,
    pub limits: Limits,
    pub version: String,
    pub offered: Option<Offered>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: SessionId,
    pub branch: Option<Branch>,
    pub changes: Option<DiffStat>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Branch {
    pub name: String,
    pub ahead: u32,
    pub behind: u32,
    pub stands: Server,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Server {
    #[default]
    Nowhere,
    WithoutIt,
    HasIt,
}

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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit {
    pub percent: u8,
    pub resets: Option<String>,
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
    pub fn of(plan: PlanUsage, now: DateTime<Utc>) -> Self {
        Self {
            five_hours: Limit::of(plan.five_hour_percent, plan.five_hour_resets_at, now),
            week: Limit::of(plan.weekly_percent, plan.weekly_resets_at, now),
        }
    }
}

impl Branch {
    fn of(git: &GitView) -> Self {
        let there = &git.snapshot;
        Self {
            name: git.branch_label(),
            ahead: there.ahead,
            behind: there.behind,
            stands: match (&there.upstream, git.remote) {
                (Some(_), _) => Server::HasIt,
                (None, true) => Server::WithoutIt,
                (None, false) => Server::Nowhere,
            },
        }
    }
}

impl Chat {
    fn of(cockpit: &Cockpit) -> Option<Self> {
        let session = cockpit.state().session(cockpit.shown_session()?)?;
        let git = cockpit.git_of(session);
        let changes = git.map(|git| git.stat());
        Some(Self {
            id: session.id,
            branch: git.map(|git| Branch::of(git)),
            changes: changes.filter(|changes| changes.files > 0),
        })
    }
}

impl Agents {
    fn of(cockpit: &Cockpit) -> Self {
        let (state, shown) = (cockpit.state(), cockpit.shown_session());
        let mut agents = Self::default();
        for session in state.on_home() {
            let name = session.shown_title().to_owned();
            match state.section_of(session) {
                HomeKey::NeedsYou => {
                    agents.waiting.push(name);
                    agents.waits_out_of_sight |= shown.is_some() && shown != Some(session.id);
                }
                HomeKey::Working => agents.working.push(name),
                _ => {}
            }
        }
        agents
    }
}

impl Facts {
    pub fn of(cockpit: &Entity<Cockpit>, cx: &App) -> Self {
        let view = cockpit.read(cx);
        let plan = view.state().plan();
        Self {
            chat: Chat::of(view),
            agents: Agents::of(view),
            limits: plan.map_or_else(Limits::default, |plan| Limits::of(plan, time::now())),
            version: about::number(cx),
            offered: release::offered(cockpit, cx),
        }
    }
}
