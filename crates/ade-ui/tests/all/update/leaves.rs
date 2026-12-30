use ade_core::{Guest, WindowId};
use ade_host::{Link, Place};
use ade_ui::quit;
use tokio::runtime::Runtime;

use super::*;
use crate::far_leaving::{an_agent, lives, somebody_works_behind_a_shut_history};
use crate::support::stored::stand_at_a_host;
use crate::support::{session, wait_until};

#[gpui_kit::test]
fn a_restart_leaves_no_agent_to_the_old_host(cx: &mut TestAppContext) {
    let (there, cx) = stand_at_a_host(cx);
    there.opens(cx);
    let (_, process) = an_agent(&there, false, cx);
    cx.update(|_, cx| quit::agents_live_at(there.host.clone().unwrap(), cx));
    let stand = Stand::with(Way::Itself, cx);
    click(ids::BAR_VERSION, cx);
    click(ids::BAR_VERSION, cx);
    assert!(asks(cx), "a resting agent is named before the restart");
    click(ids::QUESTION_OTHER, cx);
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
    click(ids::BAR_VERSION, cx);
    click(ids::BAR_VERSION, cx);
    assert!(asks(cx));
    assert!(lives(&process), "nothing stops before the answer");
    click(ids::QUESTION_OTHER, cx);
    assert_eq!(stand.begun(), 1);
    passes(1, cx);
    wait_until(cx, "the agent to be stopped", |_| !lives(&process));
}

#[gpui_kit::test]
fn a_restart_without_the_history_asks_before_it_stops_who_works(cx: &mut TestAppContext) {
    let (there, process, cx) = somebody_works_behind_a_shut_history(cx);
    let shop = BusEvent::Project(Arc::new(project("shop")));
    feed(&there.shell, cx, vec![shop]);
    let stand = Stand::with(Way::Itself, cx);
    click(ids::BAR_VERSION, cx);
    click(ids::BAR_VERSION, cx);
    assert!(asks(cx), "somebody works at the host");
    click(ids::QUESTION_ANSWER, cx);
    let waits = said("Usta 0.3, After 1 terminal", "After 1 terminal");
    assert_eq!(says(cx), waits);
    passes(10, cx);
    assert_eq!(stand.begun(), 0);
    assert!(lives(&process), "nothing stops before the answer");

    click(ids::BAR_VERSION, cx);
    click(ids::QUESTION_OTHER, cx);
    assert_eq!(stand.begun(), 1);
    passes(1, cx);
    wait_until(cx, "the agent to be stopped", |_| !lives(&process));
}

#[gpui_kit::test]
fn a_restart_asks_when_nobody_can_say_who_works(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    cx.executor().allow_parking();
    let (runtime, folder) = (Runtime::new().unwrap(), tempfile::tempdir().unwrap());
    let place = Place::of(folder.path());
    let program = PathBuf::from("/nowhere/usta-host");
    let link = Link::begins(runtime.handle(), place, program, WindowId::new(), None);
    cx.update(|_, cx| quit::agents_live_at(Arc::new(link), cx));
    let stand = Stand::with(Way::Itself, cx);
    click(ids::BAR_VERSION, cx);
    click(ids::BAR_VERSION, cx);
    assert!(asks(cx), "somebody may work there");
    click(ids::QUESTION_ANSWER, cx);
    let waits = said("Usta 0.3, After the agents", "After the agents");
    assert_eq!(says(cx), waits);
    passes(10, cx);
    assert_eq!(stand.begun(), 0);

    click(ids::BAR_VERSION, cx);
    click(ids::QUESTION_OTHER, cx);
    assert_eq!(stand.begun(), 1, "and nobody is locked in");
}

#[gpui_kit::test]
fn a_restart_asks_before_it_stops_an_agent_without_a_terminal(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    let guest = session(&project("shop"), "Round the total", AgentStatus::Working)
        .with_guest(Guest::named("gemini", "Gemini CLI"));
    let id = guest.id;
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(guest))]);
    let stand = Stand::with(Way::Itself, cx);
    click(ids::BAR_VERSION, cx);
    click(ids::BAR_VERSION, cx);
    assert!(asks(cx), "it would be stopped in its turn");
    click(ids::QUESTION_ANSWER, cx);
    assert_eq!(says(cx), said("Usta 0.3, After 1 agent", "After 1 agent"));
    passes(5, cx);
    assert_eq!(stand.begun(), 0);
    works(&shell, id, AgentStatus::Idle, cx);
    passes(5, cx);
    assert_eq!(stand.begun(), 1);
}
