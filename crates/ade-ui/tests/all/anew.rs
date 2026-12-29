use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, ElementId, Entity, Pixels, TestAppContext, VisualTestContext, px};

use crate::support::kept::call_the_projects;
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, open_session, project, session};

const RESTED: usize = 60;
const A_TURN: usize = 24;
const HALF_GONE: usize = 3;
const GOES_AT_MOST: usize = 6;
const COMES_AT_MOST: usize = 12;
const RISE: Pixels = px(4.);
const BEGAN: &str = "Reading auth.rs";
const SAME_BEGINNING: &str = "Reading login.rs";
const NOTHING_IN_COMMON: &str = "Running the tests";

struct Desk<'a> {
    shell: Entity<Shell>,
    busy: TaskSession,
    cx: &'a mut VisualTestContext,
}

#[derive(Clone, Copy, Debug)]
struct Seen {
    stands: Bounds<Pixels>,
    leaves: Option<Pixels>,
    comes: Option<Pixels>,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut busy = session(&harbor, "Biometric unlock", AgentStatus::Working);
    busy.activity = Some(BEGAN.to_owned());
    busy.tasks[0].title = BEGAN.to_owned();
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    feed(&shell, cx, events);
    call_the_projects(&shell, cx);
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

    fn sees(&mut self, place: &'static str) -> Seen {
        let id = self.busy.id;
        self.cx.update(|window, _| {
            let found = |name| window.try_find(part(place, id, name));
            let top = |name| found(name).map(|found| found.bounds().origin.y);
            Seen {
                stands: found("now")
                    .expect("the line that holds the place")
                    .bounds(),
                leaves: top("leaves"),
                comes: top("comes"),
            }
        })
    }

    fn turn(&mut self, place: &'static str, to: &str) -> (Seen, Vec<Seen>) {
        pass(RESTED, self.cx);
        let rest = self.sees(place);
        assert!(rest.leaves.is_none() && rest.comes.is_none(), "{place}");
        self.does(to);
        let mut frames = vec![self.sees(place)];
        for _ in 0..A_TURN {
            pass(1, self.cx);
            frames.push(self.sees(place));
        }
        (rest, frames)
    }

    fn calm(&mut self, on: bool) {
        self.cx
            .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(on)));
        frame(self.cx);
    }

    fn only_the_end_moves(&mut self, place: &'static str, to: &str) -> (Seen, Vec<Seen>) {
        let (rest, frames) = self.turn(place, to);
        let at_rest = rest.stands.origin;
        let mut came = false;
        for (at, seen) in frames.iter().enumerate() {
            let stands = seen.stands.origin;
            assert_eq!(stands, at_rest, "{place}: what stands moved, frame {at}");
            let both = seen.leaves.is_some() && seen.comes.is_some();
            assert!(!both, "{place}: two ends over each other, frame {at}");
            came |= seen.comes.is_some();
            let is_back = came && seen.leaves.is_some();
            assert!(!is_back, "{place}: the old end is back, frame {at}");
        }
        let goes: Vec<Pixels> = frames.iter().filter_map(|seen| seen.leaves).collect();
        let comes: Vec<Pixels> = frames.iter().filter_map(|seen| seen.comes).collect();
        assert_eq!(
            goes.first(),
            Some(&at_rest.y),
            "{place}: it leaves from its place"
        );
        assert!(
            goes.is_sorted_by(|a, b| a >= b),
            "{place}: upwards {goes:?}"
        );
        assert!(goes.iter().all(|top| at_rest.y - *top <= RISE), "{place}");
        assert!(goes.len() <= GOES_AT_MOST, "{place}: {} frames", goes.len());
        assert!(
            comes[0] > at_rest.y && comes[0] - at_rest.y <= RISE,
            "{place}"
        );
        assert!(
            comes.is_sorted_by(|a, b| a >= b),
            "{place}: from below {comes:?}"
        );
        assert!(
            comes.len() <= COMES_AT_MOST,
            "{place}: {} frames",
            comes.len()
        );
        let last = frames[frames.len() - 1];
        assert!(
            last.leaves.is_none() && last.comes.is_none(),
            "{place}: it stands"
        );
        (rest, frames)
    }

    fn hurried_words_are_plain(&mut self, place: &'static str) {
        pass(RESTED, self.cx);
        self.does(SAME_BEGINNING);
        pass(HALF_GONE, self.cx);
        self.does("Reading token.rs");
        let mut frames = HALF_GONE;
        while self.sees(place).leaves.is_some() {
            pass(1, self.cx);
            frames += 1;
        }
        assert!(
            frames <= GOES_AT_MOST,
            "{place}: nothing starts over, {frames}"
        );
        pass(COMES_AT_MOST, self.cx);
        let stands = self.sees(place);
        assert!(stands.leaves.is_none() && stands.comes.is_none(), "{place}");
        self.does("Reading keys.rs");
        let hurried = self.sees(place);
        assert!(
            hurried.leaves.is_none() && hurried.comes.is_none(),
            "{place}"
        );
    }

    fn is_simply_there(&mut self, place: &'static str) {
        pass(RESTED, self.cx);
        self.calm(true);
        self.does(NOTHING_IN_COMMON);
        let seen = self.sees(place);
        assert!(seen.leaves.is_none() && seen.comes.is_none(), "{place}");
    }
}

#[gpui_kit::test]
fn in_the_list_only_the_end_that_changed_moves(cx: &mut TestAppContext) {
    desk(cx).only_the_end_moves("sidebar", SAME_BEGINNING);
}

#[gpui_kit::test]
fn in_the_list_a_line_with_nothing_in_common_goes_then_comes(cx: &mut TestAppContext) {
    desk(cx).only_the_end_moves("sidebar", NOTHING_IN_COMMON);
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
fn on_home_only_the_end_that_changed_moves(cx: &mut TestAppContext) {
    desk(cx).only_the_end_moves("home", SAME_BEGINNING);
}

#[gpui_kit::test]
fn on_home_a_line_with_nothing_in_common_goes_then_comes(cx: &mut TestAppContext) {
    desk(cx).only_the_end_moves("home", NOTHING_IN_COMMON);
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
fn in_the_chat_only_the_end_that_changed_moves_and_what_is_beside_moves_once(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    open_session(&desk.shell, desk.cx, desk.busy.id);
    let (rest, frames) = desk.only_the_end_moves("chat", SAME_BEGINNING);
    let old = rest.stands.size.width;
    let new = frames[frames.len() - 1].stands.size.width;
    assert_ne!(old, new, "the two lines are not equally long");
    for (at, seen) in frames.iter().enumerate() {
        let wide = seen.stands.size.width;
        match seen.comes.is_some() {
            true => assert_eq!(wide, new, "frame {at}"),
            false if seen.leaves.is_some() => assert_eq!(wide, old, "frame {at}"),
            false => assert_eq!(wide, new, "frame {at}"),
        }
    }
}

#[gpui_kit::test]
fn in_the_chat_a_line_with_nothing_in_common_goes_then_comes(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    open_session(&desk.shell, desk.cx, desk.busy.id);
    desk.only_the_end_moves("chat", NOTHING_IN_COMMON);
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
fn motion_reduced_half_way_ends_a_turn_in_its_frame(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    pass(RESTED, desk.cx);
    desk.does(SAME_BEGINNING);
    pass(1, desk.cx);
    assert!(desk.sees("sidebar").leaves.is_some());
    desk.calm(true);
    let seen = desk.sees("sidebar");
    assert!(seen.leaves.is_none() && seen.comes.is_none());
}

#[gpui_kit::test]
fn a_line_that_turned_asks_for_no_more_frames(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let cockpit = cockpit(&desk.shell, desk.cx);
    cockpit.update(desk.cx, |cockpit, cx| cockpit.show_settings(cx));
    pass(RESTED, desk.cx);
    call_the_projects(&desk.shell, desk.cx);
    pass(RESTED, desk.cx);
    assert_eq!(pass(RESTED, desk.cx), 0, "a list at rest is still");
    desk.does(NOTHING_IN_COMMON);
    assert!(desk.sees("sidebar").leaves.is_some());
    let moved = pass(GOES_AT_MOST + COMES_AT_MOST, desk.cx);
    assert!(
        moved >= GOES_AT_MOST + COMES_AT_MOST - 2,
        "by itself: {moved}"
    );
    assert_eq!(pass(RESTED, desk.cx), 0, "and stands afterwards");
}
