use std::collections::HashMap;

use ade_core::{PlanSeen, PlanStep, PlanWindow, SessionId, TaskSession, time};
use chrono::{DateTime, TimeDelta, Utc};

const SAME_RESET: TimeDelta = TimeDelta::minutes(5);

struct Open {
    window: PlanWindow,
    resets_at: Option<DateTime<Utc>>,
    from_at: DateTime<Utc>,
    used: u8,
    dollars: f64,
}

impl Open {
    fn at(seen: &PlanSeen, now: DateTime<Utc>) -> Self {
        Self {
            window: seen.window.clone(),
            resets_at: seen.resets_at,
            from_at: now,
            used: seen.used,
            dollars: 0.,
        }
    }

    fn is_of_the_same_plan(&self, seen: &PlanSeen) -> bool {
        match (self.resets_at, seen.resets_at) {
            (Some(known), Some(new)) => (new - known).abs() <= SAME_RESET,
            (None, None) => true,
            _ => false,
        }
    }
}

pub(super) struct Meter {
    since: DateTime<Utc>,
    spent: HashMap<SessionId, f64>,
    open: Vec<Open>,
}

impl Default for Meter {
    fn default() -> Self {
        Self {
            since: time::now(),
            spent: HashMap::new(),
            open: Vec::new(),
        }
    }
}

impl Meter {
    fn fresh(&mut self, session: &TaskSession) -> f64 {
        let Some(total) = session.spent.as_ref().map(|spent| spent.dollars) else {
            return 0.;
        };
        match self.spent.insert(session.id, total) {
            Some(known) if total >= known => total - known,
            Some(_) => total,
            None if session.created_at >= self.since => total,
            None => 0.,
        }
    }

    pub(super) fn hears(
        &mut self,
        session: &TaskSession,
        plan: &[PlanSeen],
        now: DateTime<Utc>,
    ) -> Vec<PlanStep> {
        let fresh = self.fresh(session);
        for open in &mut self.open {
            open.dollars += fresh;
        }
        let of_the_plan = |seen: &&PlanSeen| !matches!(seen.window, PlanWindow::Model(_));
        let mut steps = Vec::new();
        for seen in plan.iter().filter(of_the_plan) {
            let known = self.open.iter().position(|open| open.window == seen.window);
            let Some(known) = known else {
                self.open.push(Open::at(seen, now));
                continue;
            };
            let open = &self.open[known];
            let rise = seen.used.saturating_sub(open.used);
            let is_the_same = open.is_of_the_same_plan(seen) && seen.used >= open.used;
            if is_the_same && rise < ade_core::forecast::LEAST_RISE {
                continue;
            }
            if is_the_same {
                steps.push(PlanStep {
                    window: seen.window.clone(),
                    resets_at: seen.resets_at,
                    from_at: open.from_at,
                    to_at: now,
                    rise,
                    dollars: open.dollars,
                });
            }
            self.open[known] = Open::at(seen, now);
        }
        steps
    }
}
