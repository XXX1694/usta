use ade_words::Told;

use crate::session::{AgentKind, AgentStatus, GateStatus, TaskSession};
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

fn last_words(session: &TaskSession, was_over: bool) -> Option<Told> {
    let is_claude = session.agent == AgentKind::Claude;
    let was_told = !session.prompt.is_empty() && session.activity.is_some();
    let rests = matches!(
        session.agent_status,
        AgentStatus::Idle | AgentStatus::ReadyForReview
    );
    let keeps_its_own = rests && (!is_claude || session.was_interrupted());
    let has_finished = is_claude && (rests || was_over);
    match was_told {
        true if keeps_its_own => None,
        true if has_finished => Some(Told::LetGo),
        _ => Some(Told::EndedWhenUstaQuit),
    }
}

fn at_rest(mut session: TaskSession, was_over: bool) -> TaskSession {
    if session.is_active() {
        let cut = cut_with_usta(&session);
        let last = match &cut {
            Some(trouble) => Some(trouble.cause.told()),
            None => last_words(&session, was_over),
        };
        let (before, last_heard) = (session.agent_status, session.updated_at);
        session.agent_status = match cut {
            Some(_) => AgentStatus::Failed,
            None => AgentStatus::Done,
        };
        session.may_have_rested_since(before, last_heard);
        if let Some(last) = last {
            session.does(last);
        }
        session.trouble = cut;
        session.asks_for_nothing();
    }
    if session.gate_status == GateStatus::Running {
        session.gate_status = GateStatus::NotRun;
    }
    session
}

pub fn rested(session: TaskSession) -> TaskSession {
    at_rest(session, false)
}

pub fn let_go(session: TaskSession) -> TaskSession {
    at_rest(session, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::change::SessionChange;
    use crate::guest::Guest;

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

    fn with_an_answer(status: AgentStatus, said: impl Into<crate::fact::Line>) -> TaskSession {
        let mut session = TaskSession::new("Totals", "Fix the total", "/work/shop");
        session.agent_status = status;
        session.does(said);
        session
    }

    #[test]
    fn who_has_finished_is_let_go_and_that_is_remembered() {
        for status in [AgentStatus::ReadyForReview, AgentStatus::Idle] {
            let done = with_an_answer(status, "The total is right now");
            let before = done.updated_at;
            let gone = SessionChange::LetGo.on(&done).unwrap();
            assert!(gone.was_let_go() && gone.updated_at >= before);
            assert_eq!(
                (gone.agent_status, &gone.trouble),
                (AgentStatus::Done, &None)
            );
            assert_eq!(SessionChange::LetGo.on(&gone), None, "it is decided once");
            assert!(rested(done).was_let_go(), "the end of Usta is no other end");
        }
        let mut quiet = with_an_answer(AgentStatus::GateFailed, "The tests are red");
        quiet = let_go(quiet);
        assert!(quiet.was_let_go() && quiet.trouble.is_none());
    }

    #[test]
    fn a_turn_the_person_stopped_stays_stopped_after_its_agent_was_let_go() {
        let stopped = let_go(with_an_answer(AgentStatus::Idle, Told::Interrupted));
        assert!(stopped.was_let_go() && stopped.was_interrupted());
    }

    #[test]
    fn who_works_or_was_ended_by_the_person_was_not_let_go() {
        let cut = let_go(with_an_answer(AgentStatus::Working, Told::Thinking));
        assert_eq!(cut.trouble.as_ref().map(|it| &it.cause), Some(&Cause::Cut));
        assert!(!cut.was_let_go());
        let ended = with_an_answer(AgentStatus::Done, Told::EndedInUsta);
        assert!(!ended.was_let_go() && SessionChange::LetGo.on(&ended).is_none());
        let begins = with_an_answer(AgentStatus::Idle, Told::Resuming);
        assert!(!begins.was_let_go(), "its agent is there");
    }

    #[test]
    fn a_change_that_waits_for_a_commit_is_ready_without_its_agent() {
        let mut done = with_an_answer(AgentStatus::ReadyForReview, "Done");
        assert_eq!(let_go(done.clone()).rests_as(), AgentStatus::Done);
        done.diff.files = 1;
        assert_eq!(let_go(done).rests_as(), AgentStatus::ReadyForReview);
    }
}
