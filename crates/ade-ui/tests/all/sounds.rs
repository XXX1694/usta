use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::sounds::{self, GATHERS, Person, Sound};
use ade_ui::{Shell, prefs};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::{cockpit, feed, frame, open, open_session, project, session};

type Heard = Arc<Mutex<Vec<(Sound, Person)>>>;

fn listens(cx: &mut VisualTestContext) -> Heard {
    let heard = Heard::default();
    let kept = Arc::clone(&heard);
    let plays = move |sound, person| kept.lock().unwrap().push((sound, person));
    cx.update(|_, cx| sounds::play_through(plays, cx));
    heard
}

fn turns(shell: &Entity<Shell>, id: SessionId, to: AgentStatus, cx: &mut VisualTestContext) {
    let mut said = cockpit(shell, cx).read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    said.agent_status = to;
    said.touch();
    said.updated_at += chrono::Duration::milliseconds(5);
    feed(shell, cx, vec![BusEvent::Session(Arc::new(said))]);
}

fn gathers(cx: &mut VisualTestContext) {
    cx.executor()
        .advance_clock(GATHERS + Duration::from_millis(1));
    frame(cx);
}

fn sounded(heard: &Heard) -> Vec<Sound> {
    let heard = std::mem::take(&mut *heard.lock().unwrap());
    heard.into_iter().map(|(sound, _)| sound).collect()
}

fn three_at_work(
    cx: &mut TestAppContext,
) -> (Entity<Shell>, [SessionId; 3], &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor");
    let sessions =
        ["Totals", "Docs", "Tests"].map(|title| session(&harbor, title, AgentStatus::Working));
    let ids = [sessions[0].id, sessions[1].id, sessions[2].id];
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend(sessions.map(|session| BusEvent::Session(Arc::new(session))));
    feed(&shell, cx, events);
    (shell, ids, cx)
}

#[gpui_kit::test]
fn a_batch_of_news_is_one_sound_and_the_one_that_matters_most(cx: &mut TestAppContext) {
    let (shell, [one, two, three], cx) = three_at_work(cx);
    let heard = listens(cx);
    turns(&shell, one, AgentStatus::ReadyForReview, cx);
    turns(&shell, two, AgentStatus::NeedsYou, cx);
    turns(&shell, three, AgentStatus::GateFailed, cx);
    assert!(sounded(&heard).is_empty(), "they gather first");
    gathers(cx);
    assert_eq!(sounded(&heard), [Sound::Waiting]);
    gathers(cx);
    assert!(sounded(&heard).is_empty(), "and then it is still");

    turns(&shell, two, AgentStatus::Working, cx);
    turns(&shell, two, AgentStatus::ReadyForReview, cx);
    gathers(cx);
    assert_eq!(sounded(&heard), [Sound::Done]);
}

#[gpui_kit::test]
fn a_session_somebody_looks_at_makes_no_sound(cx: &mut TestAppContext) {
    let (shell, [one, two, _], cx) = three_at_work(cx);
    let heard = listens(cx);
    open_session(&shell, cx, one);
    cx.update(|window, _| window.activate_window());
    frame(cx);
    turns(&shell, one, AgentStatus::NeedsYou, cx);
    gathers(cx);
    assert!(sounded(&heard).is_empty());
    turns(&shell, two, AgentStatus::NeedsYou, cx);
    gathers(cx);
    assert_eq!(sounded(&heard), [Sound::Waiting]);
}

#[gpui_kit::test]
fn one_switch_makes_it_quiet(cx: &mut TestAppContext) {
    let (shell, [one, two, _], cx) = three_at_work(cx);
    let heard = listens(cx);
    turns(&shell, one, AgentStatus::NeedsYou, cx);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.sounds = false));
    gathers(cx);
    turns(&shell, two, AgentStatus::GateFailed, cx);
    gathers(cx);
    assert!(sounded(&heard).is_empty(), "also what was on its way");
}

#[test]
fn the_files_of_the_sounds_are_written_by_usta() {
    let folder = tempfile::tempdir().unwrap();
    sounds::write_into(&folder.path().join("Resources")).unwrap();
    for sound in Sound::ALL {
        let file = folder.path().join("Resources").join(sound.file());
        assert_eq!(std::fs::read(file).unwrap(), sound.wav());
    }
}
