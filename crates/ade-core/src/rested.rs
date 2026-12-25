use ade_words::Told;

use crate::session::{AgentKind, AgentStatus, GateStatus, TaskSession};
use crate::trouble::{Cause, Trouble};

fn cut_with_usta(session: &TaskSession) -> Option<Trouble> {
    let known = session.trouble.clone().filter(|known| known.cut_short);
    let was_in_a_turn = session.agent == AgentKind::Claude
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
