use ade_ui::quit;

use super::*;
use crate::far_leaving::{an_agent, lives};
use crate::support::stored::stand_at_a_host;
use crate::support::wait_until;

#[gpui_kit::test]
fn a_restart_leaves_no_agent_to_the_old_host(cx: &mut TestAppContext) {
    let (there, cx) = stand_at_a_host(cx);
    there.opens(cx);
    let (_, process) = an_agent(&there, false, cx);
    cx.update(|_, cx| quit::agents_live_at(there.host.clone().unwrap(), cx));
    let stand = Stand::with(Way::Itself, cx);
    click(ids::SIDEBAR_RELEASE_ACT, cx);
    click(ids::SIDEBAR_RELEASE_ACT, cx);
    assert!(!asks(cx), "it only stands there");
    assert_eq!(stand.begun(), 1);
    passes(1, cx);
    wait_until(cx, "the agent to be stopped", |_| !lives(&process));
}

#[gpui_kit::test]
fn a_restart_stops_who_works_as_it_says(cx: &mut TestAppContext) {
    let (there, cx) = stand_at_a_host(cx);
    there.opens(cx);
    let (_, process) = an_agent(&there, true, cx);
    cx.update(|_, cx| quit::agents_live_at(there.host.clone().unwrap(), cx));
    let stand = Stand::with(Way::Itself, cx);
    click(ids::SIDEBAR_RELEASE_ACT, cx);
    click(ids::SIDEBAR_RELEASE_ACT, cx);
    assert!(asks(cx));
    assert!(lives(&process), "nothing stops before the answer");
    click(ids::QUESTION_OTHER, cx);
    assert_eq!(stand.begun(), 1);
    passes(1, cx);
    wait_until(cx, "the agent to be stopped", |_| !lives(&process));
}
