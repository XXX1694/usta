use std::sync::Arc;

use ade_core::forge::{MendAsk, MendStand, Mending, Outcome, Pr, PrId};
use ade_core::{AgentKind, BusEvent, SessionId};

use crate::cockpit::Cockpit;

impl Cockpit {
    pub fn mending_of(&self, session: SessionId) -> Option<&Arc<Mending>> {
        let mending = self.forge.mends.get(&session)?;
        let seen = self.pr_of(session).and_then(|known| known.seen.as_ref());
        let still_holds = |pr: &Pr| {
            let has_failed = pr.failed().next().is_some();
            let is_same = mending.head.as_ref().is_none_or(|head| *head == pr.head);
            match mending.stand {
                MendStand::Stopped(_) => has_failed && is_same,
                MendStand::Fixes { .. } => has_failed || pr.is_going() || pr.checks.is_empty(),
                MendStand::Armed | MendStand::Waits(_) | MendStand::Done(_) => true,
            }
        };
        seen.is_none_or(still_holds).then_some(mending)
    }

    pub fn may_let_claude_mend(&self, session: SessionId, pr: &Pr) -> bool {
        let is_claude = self
            .state
            .session(session)
            .is_some_and(|session| session.agent == AgentKind::Claude);
        let is_on = self
            .mending_of(session)
            .is_some_and(|mending| mending.is_on());
        let has_a_log = |job| self.log_of(job).is_some();
        let mut failed = pr.checks.iter();
        let has_failed = failed
            .any(|check| check.outcome == Outcome::Failed && check.job.is_some_and(has_a_log));
        is_claude
            && !is_on
            && has_failed
            && !pr.from_a_fork
            && (self.is_at_a_host() || self.forge.is_on_a_stage)
    }

    pub(crate) fn stages_a_mend(&mut self, mending: Option<Mending>) {
        self.forge.is_on_a_stage = true;
        let shown = self.selected_session().map(|session| session.id);
        if let Some((session, mending)) = shown.zip(mending) {
            self.forge.mends.insert(session, Arc::new(mending));
        }
    }

    fn tells_the_host(&self, session: SessionId, ask: MendAsk) {
        if let Some(bus) = &self.bus {
            bus.publish(BusEvent::Mends(session, Arc::new(ask)));
        }
    }

    pub fn lets_claude_mend(&self, session: SessionId, pr: PrId) {
        self.tells_the_host(session, MendAsk::On(pr));
    }

    pub fn stops_mending(&self, session: SessionId) {
        self.tells_the_host(session, MendAsk::Off);
    }
}
