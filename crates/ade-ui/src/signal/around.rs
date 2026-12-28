use std::rc::Rc;

use ade_core::{AgentStatus, TaskSession, Timeline, TimelineItem};

use super::{Files, Turn};
use crate::cockpit::{Awaited, Cockpit, Link};
use crate::evidence::Judged;
use crate::forge::PrMood;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Around {
    pub(crate) awaited: Option<Awaited>,
    pub is_open: bool,
    pub starts: bool,
    pub queued: usize,
    pub asks_in_the_terminal: bool,
    pub turn: Turn,
    pub(crate) judged: Option<Rc<Judged>>,
    pub(crate) pass_is_over: bool,
    pub(crate) is_proven_anew: bool,
    pub is_clean: bool,
    pub holds_its_work: bool,
    pub left_nothing: bool,
    pub is_unsent: bool,
    pub awaits_its_proof: bool,
    pub approved: Vec<String>,
    pub pr: Option<(PrMood, String)>,
}

impl Around {
    pub fn of(session: &TaskSession, cockpit: &Cockpit) -> Self {
        let state = cockpit.state();
        let timeline = state.timeline(session.id);
        let is_asked = session.agent_status == AgentStatus::NeedsYou;
        let asks_in_the_terminal = timeline
            .filter(|_| is_asked)
            .and_then(Timeline::awaiting_user)
            .is_some_and(waits_in_the_terminal);
        let has_rested = !is_asked && !session.main_agent_works();
        let turn = timeline.filter(|_| has_rested);
        let turn = turn.map(|timeline| cockpit.turns().of(session.id, timeline));
        let is_clean = session.diff.files == 0
            && cockpit.git_of(session).is_some()
            && !cockpit.has_new_commits(session);
        let holds_its_own = cockpit.has_loose_work(session);
        let holds_its_own = holds_its_own.or_else(|| cockpit.has_edited(session));
        let turn = turn.unwrap_or_default();
        let took_back = is_clean && cockpit.took_its_edits_back(session);
        let left_nothing = turn.files == Files::Edited && took_back;
        let has_done = turn.files == Files::Edited || turn.has_run_something;
        let has_worked = turn.asked_at.is_some() && has_done;
        let may_be_done = has_worked && !session.was_interrupted();
        let awaits_its_proof = may_be_done && cockpit.is_waiting_for_a_proof(session);
        let proof = cockpit.proof_of(session);
        let is_proven_anew = proof.is_some_and(|proof| Some(proof.began_at) >= turn.asked_at);
        let approved = session.project_id.map(|id| cockpit.approved_checks(id));
        let approved = approved.unwrap_or_default().iter();
        Self {
            awaited: state.awaited(session),
            is_open: state.is_open(session),
            starts: cockpit.agent_link(session) == Link::Starting,
            queued: cockpit.queued_for(session.id),
            asks_in_the_terminal,
            turn,
            is_proven_anew,
            judged: cockpit.judged(session),
            pass_is_over: !cockpit.pass_holds(session),
            is_clean,
            holds_its_work: holds_its_own == Some(true) && session.diff.files > 0,
            left_nothing,
            is_unsent: cockpit
                .git_of(session)
                .is_some_and(|git| git.waits_to_be_sent()),
            awaits_its_proof,
            approved: approved.map(|check| check.name.clone()).collect(),
            pr: cockpit.pr_told(session.id),
        }
    }
}

fn waits_in_the_terminal(item: &TimelineItem) -> bool {
    match item {
        TimelineItem::Permission(event) | TimelineItem::Question(event) => {
            event.waits_in_terminal() && !event.is_shown_elsewhere()
        }
        _ => false,
    }
}
