use super::beat::{Beat, Cue, Move, Role, Who};
use super::sign_in::BASE;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const ASKED: &str = "Try adding an expense on every device, in the dark and with large text too.";
const STARTED: &str = "I walked through it once on the phone and saved the steps as **Add an expense**. It runs on three devices now, each as it is and dark with large text.";
const FOUND: &str = "Five of six lanes pass. On the Pixel with large text **Settle up** is pushed out of its card, so nobody can press it there. I'll let the row wrap.";

pub(super) const GOING: Role = Role {
    title: "Add an expense",
    prompt: ASKED,
    status: AgentStatus::Working,
    gate: GateStatus::Passed,
    activity: Some("Runs a scenario on three devices"),
    tasks: &[],
    context: 58_300,
    began: 640,
    turn: 46,
    beats: &[Beat::Prompt(ASKED), Beat::Play(&[Step::Say(STARTED)])],
    cues: &[Cue {
        after: 1_200,
        moves: &[Move::Does(Who::Main, &Step::Say(FOUND))],
    }],
    ..BASE
};

pub(super) const OVER: Role = Role {
    status: AgentStatus::ReadyForReview,
    activity: None,
    ..GOING
};
