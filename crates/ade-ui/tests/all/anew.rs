use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, Pixels, TestAppContext, VisualTestContext, px};

use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, open_session, project, session};

const RESTED: usize = 60;
const HALF_GONE: usize = 3;
const OLD_WORDS_LEFT: usize = 6;
const NEW_WORDS_STAND: usize = 13;
const RISE: Pixels = px(4.);

struct Desk<'a> {
    shell: Entity<Shell>,
    busy: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut busy = session(&harbor, "Biometric unlock", AgentStatus::Working);
    busy.activity = Some("Reading auth.rs".to_owned());
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    feed(&shell, cx, events);
    Desk { shell, busy, cx }
}

fn part(place: &'static str, id: SessionId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(ids::said_now(place, id)), name.into())
}

impl Desk<'_> {
    fn does(&mut self, now: &str) {
        self.busy.activity = Some(now.to_owned());
        self.busy.tasks[0].title = now.to_owned();
        self.busy.touch();
        let told = BusEvent::Session(Arc::new(self.busy.clone()));
        feed(&self.shell, self.cx, vec![told]);
    }

    fn top(&mut self, place: &'static str, name: &'static str) -> Option<Pixels> {
        let id = part(place, self.busy.id, name);
        self.cx.update(|window, _| {
            let found = window.try_find(id)?;
            Some(found.bounds().origin.y)
        })
    }

    fn stands(&mut self, place: &'static str) -> Pixels {
        self.top(place, "now")
            .expect("the line of what is done now")
    }

    fn leaves(&mut self, place: &'static str) -> bool {
        self.top(place, "before").is_some()
    }

    fn calm(&mut self, on: bool) {
        self.cx
            .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(on)));
        frame(self.cx);
    }

    fn turns_softly(&mut self, place: &'static str) {
        pass(RESTED, self.cx);
        let rest = self.stands(place);
        assert!(!self.leaves(place), "{place}: nothing leaves at rest");

        self.does("Running the tests");
        let begins = self.stands(place);
        assert_eq!(begins - rest, RISE, "{place}: the new words begin below");
        assert!(self.leaves(place), "{place}: the old words are still there");

        pass(HALF_GONE, self.cx);
        let between = self.stands(place);
        assert!(between > rest && between < begins, "{place}: {between}");
        assert!(self.leaves(place), "{place}: the old words go, not cut");

        pass(OLD_WORDS_LEFT - HALF_GONE, self.cx);
        assert!(!self.leaves(place), "{place}: the old words left first");
        assert!(self.stands(place) > rest, "{place}: the new still come");

        pass(NEW_WORDS_STAND - OLD_WORDS_LEFT, self.cx);
        assert_eq!(self.stands(place), rest, "{place}: they stand");
    }

    fn hurried_words_are_plain(&mut self, place: &'static str) {
        pass(RESTED, self.cx);
        let rest = self.stands(place);
        self.does("Reading login.rs");
        pass(HALF_GONE, self.cx);
        self.does("Reading token.rs");
        assert!(!self.leaves(place), "{place}: unread words leave no trace");
        let goes_on = self.stands(place);
        assert!(
            goes_on > rest && goes_on - rest < RISE,
            "{place}: {goes_on}"
        );
        pass(NEW_WORDS_STAND, self.cx);
        self.does("Reading keys.rs");
        assert_eq!(self.stands(place), rest, "{place}: a hurry moves nothing");
        assert!(!self.leaves(place));
    }

    fn is_simply_there(&mut self, place: &'static str) {
        pass(RESTED, self.cx);
        let rest = self.stands(place);
        self.calm(true);
        self.does("Running the tests");
        assert_eq!(self.stands(place), rest, "{place}: at its place at once");
        assert!(!self.leaves(place), "{place}: the old words are cut");
    }
}

#[gpui_kit::test]
fn in_the_list_what_an_agent_does_now_turns_softly(cx: &mut TestAppContext) {
    desk(cx).turns_softly("sidebar");
}

#[gpui_kit::test]
fn in_the_list_steps_too_quick_to_read_are_plain(cx: &mut TestAppContext) {
    desk(cx).hurried_words_are_plain("sidebar");
}

#[gpui_kit::test]
fn in_the_list_reduced_motion_swaps_the_words(cx: &mut TestAppContext) {
    desk(cx).is_simply_there("sidebar");
}

#[gpui_kit::test]
fn on_home_what_an_agent_does_now_turns_softly(cx: &mut TestAppContext) {
    desk(cx).turns_softly("home");
}

#[gpui_kit::test]
fn on_home_steps_too_quick_to_read_are_plain(cx: &mut TestAppContext) {
    desk(cx).hurried_words_are_plain("home");
}

#[gpui_kit::test]
fn on_home_reduced_motion_swaps_the_words(cx: &mut TestAppContext) {
    desk(cx).is_simply_there("home");
}

#[gpui_kit::test]
fn in_the_chat_what_the_agent_does_now_turns_softly(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    open_session(&desk.shell, desk.cx, desk.busy.id);
    desk.turns_softly("chat");
}

#[gpui_kit::test]
fn in_the_chat_steps_too_quick_to_read_are_plain(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    open_session(&desk.shell, desk.cx, desk.busy.id);
    desk.hurried_words_are_plain("chat");
}

#[gpui_kit::test]
fn in_the_chat_reduced_motion_swaps_the_words(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    open_session(&desk.shell, desk.cx, desk.busy.id);
    desk.is_simply_there("chat");
}

#[gpui_kit::test]
fn a_line_that_turned_asks_for_no_more_frames(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let cockpit = cockpit(&desk.shell, desk.cx);
    cockpit.update(desk.cx, |cockpit, cx| cockpit.show_settings(cx));
    pass(RESTED, desk.cx);
    assert_eq!(pass(RESTED, desk.cx), 0, "a list at rest is still");
    desk.does("Running the tests");
    assert!(desk.leaves("sidebar"));
    let moved = pass(NEW_WORDS_STAND, desk.cx);
    assert!(moved >= NEW_WORDS_STAND - 1, "it moves by itself: {moved}");
    assert_eq!(pass(RESTED, desk.cx), 0, "and stands afterwards");
}
