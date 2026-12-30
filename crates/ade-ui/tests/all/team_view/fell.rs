use std::sync::Arc;

use super::stage::{Set, WIDE, set};
use crate::support::agent::written;
use crate::support::{feed, trace};
use ade_core::{
    AgentStatus, BusEvent, EventId, Scene, Standing, TaskSession, TraceKind, TracePayload,
};
use ade_ui::ids;
use gpui_kit::TestAppContext;

const MAIN_DECIDES: &str = "The main agent decides what to do next.";
const ASK_THE_MAIN_AGENT: &str =
    "Nobody will start it again by itself. You can ask the main agent to.";

fn until_one_fails(set: &mut Set<'_>) -> EventId {
    loop {
        let failed = (0..4).find(|at| set.standing(*at) == Standing::Failed);
        if let Some(at) = failed {
            set.rest();
            return set.key(at);
        }
        assert!(set.cues_left() > 0, "nobody fails in this scene");
        set.cue(1);
    }
}

fn the_main_agent_ends_its_turn(set: &mut Set<'_>) {
    set.stands_with(|session| session.agent_status = AgentStatus::Idle);
}

fn fails_because(set: &mut Set<'_>, member: EventId, why: &str) {
    let id = set.shown();
    let session = set.cockpit.read_with(set.cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    let mut fault = trace(&session, TraceKind::Error, why).with_payload(TracePayload::Text {
        text: why.to_owned(),
    });
    fault.parent_id = Some(member);
    feed(&set.shell, set.cx, vec![BusEvent::Trace(Arc::new(fault))]);
    set.rest();
}

#[gpui_kit::test]
fn while_the_main_agent_leads_a_failed_agent_only_says_who_decides(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let failed = until_one_fails(&mut set);

    set.click(ids::team_member(Some(failed)));

    assert!(set.sees(ids::TEAM_PAGE));
    assert!(!set.label(ids::TEAM_WHY).is_empty(), "it says why it fell");
    assert_eq!(set.label(ids::TEAM_NEXT), MAIN_DECIDES);
    assert!(!set.sees(ids::TEAM_AGAIN), "the main agent is at it");
}

#[gpui_kit::test]
fn a_failed_agent_nobody_leads_offers_to_ask_the_main_agent(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let failed = until_one_fails(&mut set);
    fails_because(&mut set, failed, "The disk is full");
    the_main_agent_ends_its_turn(&mut set);
    set.click(ids::team_member(Some(failed)));
    assert_eq!(set.label(ids::TEAM_WHY), "The disk is full");
    assert_eq!(set.label(ids::TEAM_NEXT), ASK_THE_MAIN_AGENT);
    assert_eq!(written(&set.shell, set.cx), "", "nothing is written yet");

    set.click(ids::TEAM_AGAIN);

    let draft = written(&set.shell, set.cx);
    assert!(draft.contains("failed: The disk is full."), "{draft}");
    assert!(
        draft.ends_with("Start it again with the same task."),
        "{draft}"
    );
    assert_eq!(
        set.standing_of(failed),
        Standing::Failed,
        "nothing was sent"
    );
}

#[gpui_kit::test]
fn a_cause_that_is_known_keeps_its_own_advice_beside_the_offer(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let failed = until_one_fails(&mut set);
    the_main_agent_ends_its_turn(&mut set);

    set.click(ids::team_member(Some(failed)));

    let next = set.label(ids::TEAM_NEXT);
    assert!(
        !next.is_empty() && next != MAIN_DECIDES && next != ASK_THE_MAIN_AGENT,
        "{next}"
    );
    assert!(set.sees(ids::TEAM_AGAIN));
}
