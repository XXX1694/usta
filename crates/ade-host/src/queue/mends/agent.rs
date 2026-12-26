use ade_core::forge::AgentIs;
use ade_core::{AgentStatus, Cause, SessionId, TaskSession, TerminalId, Trouble};
use chrono::{DateTime, Utc};

use super::one::Mend;
use crate::queue::drive::{Drive, said};

fn held_by(trouble: &Trouble, now: DateTime<Utc>) -> AgentIs {
    let is_a_limit = matches!(trouble.cause, Cause::Limit(_));
    let is_going = is_a_limit && !trouble.is_over;
    let until = trouble.resets_at.filter(|until| is_going && *until > now);
    until.map_or(AgentIs::WaitingForYou, AgentIs::Limited)
}

impl Mend {
    pub(super) fn agent_in(
        &self,
        session: &TaskSession,
        terminal: Option<TerminalId>,
        now: DateTime<Utc>,
    ) -> AgentIs {
        if terminal.is_none() {
            return AgentIs::Gone;
        }
        if let Some(trouble) = &session.trouble {
            return held_by(trouble, now);
        }
        match session.agent_status {
            AgentStatus::Working => AgentIs::AtWork,
            AgentStatus::NeedsYou => AgentIs::WaitingForYou,
            _ if self.has_answered(session, now) => AgentIs::Answered,
            _ => AgentIs::AtRest,
        }
    }
}

impl Drive {
    pub(super) async fn recalls_the_last(&mut self, id: SessionId) {
        let mend = self.mends.known.get(&id);
        let key = mend.and_then(|mend| mend.repair.keys().last().map(|(key, _)| key));
        let Some(key) = key else {
            return;
        };
        let send = match self.desk.asks(move |store| store.send(&key)).await {
            Ok(send) => send,
            Err(error) => return said(Err(error)),
        };
        if let Some(mend) = self.mends.known.get_mut(&id) {
            mend.heard_at = send.and_then(|send| send.heard_at.or(send.typed_at));
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::forge::{Repair, Repo};
    use ade_core::{Limit, time};
    use chrono::TimeDelta;

    use super::*;

    fn mend(heard_ago: Option<i64>) -> Mend {
        let pr = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
        let mut mend = Mend::of(Repair::of(pr));
        mend.heard_at = heard_ago.map(|ago| time::now() - TimeDelta::seconds(ago));
        mend
    }

    fn session(status: AgentStatus) -> TaskSession {
        let mut session = TaskSession::new("Splits", "", "/work");
        session.agent_status = status;
        session
    }

    #[test]
    fn who_holds_the_repair_is_named() {
        let (now, here) = (time::now(), Some(TerminalId::new()));
        let idle = session(AgentStatus::Idle);
        let is = |heard, session: &TaskSession| mend(heard).agent_in(session, here, now);
        assert_eq!(mend(None).agent_in(&idle, None, now), AgentIs::Gone);
        assert_eq!(is(None, &idle), AgentIs::AtRest);
        assert_eq!(is(Some(2), &idle), AgentIs::AtRest, "the turn begins");
        assert_eq!(
            is(Some(60), &idle),
            AgentIs::Answered,
            "after a restart the host did not see the end of the turn"
        );
        assert_eq!(
            is(Some(60), &session(AgentStatus::Working)),
            AgentIs::AtWork
        );
        let asks = session(AgentStatus::NeedsYou);
        assert_eq!(is(Some(60), &asks), AgentIs::WaitingForYou);
    }

    #[test]
    fn a_limit_is_waited_for_and_any_other_trouble_needs_the_person() {
        let (now, here) = (time::now(), Some(TerminalId::new()));
        let resets = now + TimeDelta::minutes(20);
        let limit = || Trouble::new(Cause::Limit(Limit::FiveHour));
        for (trouble, wanted) in [
            (limit().resetting(Some(resets)), AgentIs::Limited(resets)),
            (limit().resetting(Some(now)), AgentIs::WaitingForYou),
            (limit(), AgentIs::WaitingForYou),
            (Trouble::new(Cause::SignedOut), AgentIs::WaitingForYou),
        ] {
            let mut session = session(AgentStatus::Idle);
            session.trouble = Some(trouble);
            assert_eq!(mend(Some(60)).agent_in(&session, here, now), wanted);
        }
    }
}
