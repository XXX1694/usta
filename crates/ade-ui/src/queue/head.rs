use ade_core::{Cause, PlanUsage, ProjectId, QueueDo, QueueReason, QueueStep, QueuedTask, Trouble};
use ade_words as say;
use chrono::{DateTime, Utc};

use crate::cockpit::Queued;
use crate::trouble::{comes_at, reset_time, told};

const WHOLE: u8 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    FiveHours,
    Week,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    pub used: u8,
    pub stops: u8,
    pub of: Window,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stands {
    HostWasDown,
    Trouble(Cause),
    Paused { finish: usize },
    Limit(Option<DateTime<Utc>>),
    Reserve(Option<DateTime<Utc>>),
    Spends(DateTime<Utc>),
    Battery,
    Unopened(ProjectId, String),
    AskedMany(usize),
    NotKnownYet,
    Usual,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub stands: Stands,
    pub bar: Option<Bar>,
    kept: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Act {
    pub label: &'static str,
    pub wants: QueueDo,
    pub is_offered: bool,
}

fn bar_of(plan: PlanUsage, stops: u8, now: DateTime<Utc>) -> Option<Bar> {
    let of = |of, used: Option<u8>, resets: Option<DateTime<Utc>>| {
        let is_past = resets.is_some_and(|at| at <= now);
        let used = used.map(|used| if is_past { 0 } else { used })?;
        Some(Bar { used, stops, of })
    };
    let week = of(Window::Week, plan.weekly_percent, plan.weekly_resets_at);
    let hours = of(
        Window::FiveHours,
        plan.five_hour_percent,
        plan.five_hour_resets_at,
    );
    week.into_iter().chain(hours).max_by_key(|bar| bar.used)
}

fn waits_for(tasks: &[&QueuedTask], why: &QueueReason) -> bool {
    tasks.iter().any(|task| task.reason.as_ref() == Some(why))
}

fn soonest(tasks: &[&QueuedTask], is_it: impl Fn(&QueueReason) -> bool) -> Option<When> {
    let mut stopped = tasks
        .iter()
        .filter(|task| task.step == QueueStep::Limited)
        .filter(|task| task.reason.as_ref().is_some_and(&is_it))
        .peekable();
    stopped.peek()?;
    Some(When(stopped.filter_map(|task| task.continue_at).min()))
}

struct When(Option<DateTime<Utc>>);

fn is_a_limit(why: &QueueReason) -> bool {
    matches!(
        why,
        QueueReason::FiveHour | QueueReason::Weekly | QueueReason::Unnamed
    )
}

impl Head {
    pub fn of(queued: &Queued, plan: Option<PlanUsage>, now: DateTime<Utc>) -> Self {
        let rules = queued.rules();
        let tasks: Vec<&QueuedTask> = queued.not_over().map(|task| &**task).collect();
        let stops = WHOLE.saturating_sub(rules.reserve);
        let bar = plan.and_then(|plan| bar_of(plan, stops, now));
        let resets = plan.and_then(|plan| match bar?.of {
            Window::FiveHours => plan.five_hour_resets_at,
            Window::Week => plan.weekly_resets_at,
        });
        let asked = tasks.iter().filter(|task| task.step == QueueStep::Asked);
        let finish = tasks.iter().filter(|task| task.step.holds_a_place());
        let limit = soonest(&tasks, is_a_limit);
        let reserve = soonest(&tasks, |why| *why == QueueReason::Reserve);
        let is_kept = reserve.is_some() || waits_for(&tasks, &QueueReason::Reserve);
        let stands = if waits_for(&tasks, &QueueReason::HostWasDown) {
            Stands::HostWasDown
        } else if let Some(cause) = rules.why.clone().filter(|_| rules.paused) {
            Stands::Trouble(cause)
        } else if rules.paused {
            Stands::Paused {
                finish: finish.count(),
            }
        } else if let Some(When(at)) = limit {
            Stands::Limit(at)
        } else if is_kept {
            Stands::Reserve(reserve.and_then(|When(at)| at).or(resets))
        } else if let Some(until) = rules.spends_until.filter(|until| *until > now) {
            Stands::Spends(until)
        } else if waits_for(&tasks, &QueueReason::Battery) {
            Stands::Battery
        } else if waits_for(&tasks, &QueueReason::AskedMany) {
            Stands::AskedMany(asked.count())
        } else if bar.is_none() {
            Stands::NotKnownYet
        } else {
            Stands::Usual
        };
        Self {
            stands,
            bar,
            kept: rules.reserve,
        }
    }

    pub fn beside_an_unopened(mut self, unopened: Option<(ProjectId, String)>) -> Self {
        let stands_still = matches!(
            self.stands,
            Stands::HostWasDown | Stands::Trouble(_) | Stands::Paused { .. }
        );
        if let Some((project, name)) = unopened.filter(|_| !stands_still) {
            self.stands = Stands::Unopened(project, name);
        }
        self
    }

    pub fn opens(&self) -> Option<ProjectId> {
        match self.stands {
            Stands::Unopened(project, _) => Some(project),
            _ => None,
        }
    }

    pub fn shows_a_bar(&self) -> bool {
        matches!(
            self.stands,
            Stands::Limit(_) | Stands::Reserve(_) | Stands::Spends(_) | Stands::Usual
        )
    }

    pub fn has_a_line_over(&self) -> bool {
        self.shows_a_bar() && self.bar.is_some()
    }

    pub fn has_a_line_under(&self) -> bool {
        !self.has_a_line_over() && (self.act().is_some() || self.opens().is_some())
    }

    pub fn leaves_room_for_a_forecast(&self) -> bool {
        !matches!(
            self.stands,
            Stands::HostWasDown | Stands::Limit(_) | Stands::Reserve(_)
        )
    }

    pub fn is_bright(&self) -> bool {
        matches!(
            self.stands,
            Stands::HostWasDown
                | Stands::Trouble(_)
                | Stands::Paused { .. }
                | Stands::Reserve(_)
                | Stands::Unopened(..)
        )
    }

    pub fn told(&self, now: DateTime<Utc>) -> String {
        let comes = |at: DateTime<Utc>| comes_at(at, now);
        let used = self.bar.map_or(WHOLE - self.kept, |bar| bar.used);
        match &self.stands {
            Stands::HostWasDown => say::queue::host_was_down().to_owned(),
            Stands::Trouble(cause) => {
                let why = told(&Trouble::new(cause.clone()), now).headline;
                say::queue::paused_by(why)
            }
            Stands::Paused { finish: 0 } => say::queue::paused().to_owned(),
            Stands::Paused { finish } => say::queue::paused_with_so_many(*finish),
            Stands::Limit(Some(at)) => say::queue::limit_until(comes(*at)),
            Stands::Limit(None) => say::queue::limit().to_owned(),
            Stands::Reserve(Some(at)) => say::queue::reserve_until(used, self.kept, comes(*at)),
            Stands::Reserve(None) => say::queue::reserve(used, self.kept),
            Stands::Spends(until) => say::queue::spends_until(self.kept, reset_time(*until, now)),
            Stands::Battery => say::queue::battery().to_owned(),
            Stands::Unopened(_, name) => say::queue::never_opened_in(name),
            Stands::AskedMany(many) => say::queue::asked_many(*many),
            Stands::NotKnownYet => say::queue::not_known_yet().to_owned(),
            Stands::Usual => match self.bar {
                Some(Bar {
                    of: Window::Week,
                    stops,
                    ..
                }) => say::queue::used_of_the_week(used, stops),
                Some(Bar { stops, .. }) => say::queue::used_of_five_hours(used, stops),
                None => say::queue::not_known_yet().to_owned(),
            },
        }
    }

    pub fn act(&self) -> Option<Act> {
        let act = |label, wants, is_offered| {
            Some(Act {
                label,
                wants,
                is_offered,
            })
        };
        match self.stands {
            Stands::HostWasDown => act(say::queue::continue_the_queue(), QueueDo::Resume, true),
            Stands::Trouble(_) | Stands::Paused { .. } => {
                act(say::queue::go_on(), QueueDo::Resume, true)
            }
            Stands::Reserve(_) => act(say::queue::spend_too(), QueueDo::SpendReserve, true),
            Stands::Spends(_) => act(say::queue::keep_again(), QueueDo::KeepReserve, false),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
