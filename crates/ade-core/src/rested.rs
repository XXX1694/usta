use ade_words::Told;

use crate::session::{AgentStatus, GateStatus, TaskSession};
use crate::trouble::{Cause, Trouble};

fn cut_with_usta(session: &TaskSession) -> Option<Trouble> {
    let known = session.trouble.clone().filter(|known| known.cut_short);
    let was_in_a_turn = session.talks_in_the_chat()
        && !session.prompt.is_empty()
        && matches!(
            session.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        );
    known.or(was_in_a_turn.then(|| {
        let mut cut = Trouble::new(Cause::Cut).cutting_short(true);
        cut.since = session.updated_at;
        cut
    }))
}

pub fn rested(mut session: TaskSession) -> TaskSession {
    if session.is_active() {
        let cut = cut_with_usta(&session);
        let rested = matches!(
            session.agent_status,
            AgentStatus::Idle | AgentStatus::ReadyForReview
        );
        let keeps_its_words = rested && !session.prompt.is_empty() && session.activity.is_some();
        let (before, last_heard) = (session.agent_status, session.updated_at);
        session.agent_status = match cut {
            Some(_) => AgentStatus::Failed,
            None => AgentStatus::Done,
        };
        session.may_have_rested_since(before, last_heard);
        match &cut {
            Some(trouble) => session.does(trouble.cause.told()),
            None if keeps_its_words => {}
            None => session.does(Told::EndedWhenUstaQuit),
        }
        session.trouble = cut;
        session.asks_for_nothing();
    }
    if session.gate_status == GateStatus::Running {
        session.gate_status = GateStatus::NotRun;
    }
    session
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guest::Guest;
    use crate::session::AgentKind;

    fn after_a_fall(session: TaskSession) -> (AgentStatus, Option<Cause>) {
        let mut session = session.with_agent_status(AgentStatus::Working);
        session.prompt = "Fix the rounding".to_owned();
        let rests = rested(session);
        (rests.agent_status, rests.trouble.map(|cut| cut.cause))
    }

    #[test]
    fn whoever_talks_in_the_chat_is_cut_off_and_a_shell_just_ends() {
        let session = || TaskSession::new("Totals", "", "/work/shop");
        let cut = (AgentStatus::Failed, Some(Cause::Cut));
        assert_eq!(after_a_fall(session()), cut);
        let guest = Guest::named("gemini", "Gemini CLI");
        assert_eq!(after_a_fall(session().with_guest(guest)), cut);
        let shell = session().with_agent(AgentKind::Shell);
        assert_eq!(after_a_fall(shell), (AgentStatus::Done, None));
    }
}
