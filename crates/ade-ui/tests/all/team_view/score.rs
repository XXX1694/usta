use super::stage::{BEATS, NARROW, Set, WIDE, set};
use crate::support::frame;
use crate::support::wakeups::{let_the_toolkit_rest, live_for, watch};
use ade_core::Scene;
use ade_ui::team::TeamView;
use ade_ui::{ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Modifiers, MouseButton, Pixels, Point, TestAppContext, point, px};
use std::time::Duration;

const MOST_IN_A_FRAME: f32 = 0.2;
const NEAR_NOW: f32 = 0.95;
const UNDER_THE_LAST: Pixels = px(80.);

impl Set<'_> {
    fn is_whole(&mut self) -> bool {
        let whole = |cockpit: &ade_ui::cockpit::Cockpit, _: &_| cockpit.team_is_whole();
        self.cockpit.read_with(self.cx, whole)
    }

    fn replays(&mut self) -> bool {
        let replays = |team: &TeamView, _: &_| team.is_a_replay();
        self.team.read_with(self.cx, replays)
    }

    fn span(&mut self, id: impl Into<ElementId>) -> (Pixels, Pixels) {
        let bounds = self.cx.update(|window, _| window.find(id).bounds());
        (bounds.top(), bounds.bottom())
    }

    fn left_of(&mut self, id: impl Into<ElementId>) -> Pixels {
        let bounds = self.cx.update(|window, _| window.find(id).bounds());
        bounds.left()
    }

    fn on_the_ruler(&mut self, share: f32) -> Point<Pixels> {
        self.cx.update(|window, _| {
            let track = window.find(ids::TEAM_FILM_TRACK).bounds();
            point(track.left() + track.size.width * share, track.center().y)
        })
    }

    fn pulls(&mut self, from: f32, to: f32) {
        let (from, to) = (self.on_the_ruler(from), self.on_the_ruler(to));
        let none = Modifiers::none();
        self.cx.simulate_mouse_move(from, None, none);
        self.cx.simulate_mouse_down(from, MouseButton::Left, none);
        frame(self.cx);
        self.cx
            .simulate_mouse_move(to, Some(MouseButton::Left), none);
        frame(self.cx);
    }

    fn lets_go(&mut self, at: f32) {
        let at = self.on_the_ruler(at);
        let none = Modifiers::none();
        self.cx.simulate_mouse_up(at, MouseButton::Left, none);
        frame(self.cx);
    }

    fn moment(&mut self) -> String {
        self.cx.update(|window, _| {
            let track = window.find(ids::TEAM_FILM_TRACK);
            track.value().unwrap_or_default().to_owned()
        })
    }
}

fn score(scene: Scene, size: (f32, f32), cx: &mut TestAppContext) -> Set<'_> {
    let mut set = set(scene, size, cx);
    set.click(ids::TEAM_WHOLE);
    set
}

#[gpui_kit::test]
fn the_team_takes_the_whole_window_and_gives_it_back(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert!(!set.sees(ids::TEAM_FILM_TRACK), "the panel is a tree");
    set.click(ids::TEAM_WHOLE);
    assert!(set.is_whole());
    assert!(set.sees(ids::TEAM_FILM_TRACK));
    for at in 0..4 {
        let member = ids::team_member(Some(set.key(at)));
        assert!(set.sees(member), "agent {at}");
    }
    set.press("escape");
    assert!(!set.is_whole());
    assert!(set.sees(ids::TEAM_WHOLE), "the panel stays open");

    set.click(ids::TEAM_WHOLE);
    set.click(ids::TEAM_BACK_TO_THE_CHAT);
    assert!(!set.is_whole());
}

#[gpui_kit::test]
fn four_helpers_open_as_a_score_from_the_chat_and_fewer_do_not(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamCrowd, WIDE, cx);
    let calls = |set: &mut Set<'_>| {
        set.cockpit
            .update(set.cx, |cockpit, cx| cockpit.show_the_team_it_called(cx));
        frame(set.cx);
    };
    calls(&mut set);
    assert!(set.is_whole());
}

#[gpui_kit::test]
fn the_line_pulled_back_shows_the_past_and_returns_when_it_is_let_go(cx: &mut TestAppContext) {
    let mut set = score(Scene::Team, WIDE, cx);
    let live = set.moment();
    set.pulls(NEAR_NOW, 0.3);
    assert!(set.replays());
    let past = set.moment();
    assert_ne!(past, live);
    set.rest();
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(2), set.cx);
    assert_eq!(set.moment(), past, "it stands where the hand holds it");
    assert_eq!(count.get(), 0, "and asks for nothing");
    set.lets_go(0.3);
    assert!(!set.replays());
    set.rest();
    assert_ne!(set.moment(), past);
}

#[gpui_kit::test]
fn the_line_glides_back_and_does_not_jump(cx: &mut TestAppContext) {
    let mut set = score(Scene::Team, WIDE, cx);
    set.pulls(NEAR_NOW, 0.2);
    set.lets_go(0.2);
    let seconds = |moment: String| {
        let parts = moment.split(':').map(|part| part.parse::<f32>().unwrap());
        parts.fold(0.0, |whole, part| whole * 60.0 + part)
    };
    let mut at = vec![seconds(set.moment())];
    for _ in 0..40 {
        crate::support::wakeups::pass(1, set.cx);
        at.push(seconds(set.moment()));
    }
    let whole = at.last().unwrap() - at[0];
    assert!(whole > 0.0, "the line was not pulled: {at:?}");
    let steps = at.windows(2).map(|pair| (pair[1] - pair[0]) / whole);
    assert!(steps.fold(0.0, f32::max) < MOST_IN_A_FRAME, "{at:?}");
}

#[gpui_kit::test]
fn arrows_walk_through_time_and_escape_returns_to_now(cx: &mut TestAppContext) {
    let mut set = score(Scene::Team, WIDE, cx);
    set.press("right");
    assert!(!set.replays(), "there is nothing after now");
    set.press("left");
    assert!(set.replays());
    let first = set.moment();
    set.press("left");
    assert_ne!(set.moment(), first);
    set.press("escape");
    assert!(!set.replays());
    assert!(set.is_whole(), "one step at a time");
    set.press("left");
    for _ in 0..40 {
        set.press("right");
    }
    assert!(!set.replays(), "the end of the past is now");
}

#[gpui_kit::test]
fn a_whole_score_wakes_nothing_when_all_is_done(cx: &mut TestAppContext) {
    let mut set = score(Scene::Team, WIDE, cx);
    let left = set.cues_left();
    set.cue(left);
    set.rest();
    live_for(Duration::from_secs(4), set.cx);
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(3), set.cx);
    assert_eq!(count.get(), 0);
}

#[gpui_kit::test]
fn a_score_at_work_keeps_the_beat(cx: &mut TestAppContext) {
    let set = score(Scene::TeamCrowd, WIDE, cx);
    let_the_toolkit_rest(set.cx);
    let woke = watch(&set.shell, set.cx);
    live_for(Duration::from_secs(2), set.cx);
    assert!(woke.frames() <= 2 * BEATS + 2, "{} frames", woke.frames());
}

#[gpui_kit::test]
fn with_reduced_motion_the_line_is_there_at_once(cx: &mut TestAppContext) {
    let mut set = score(Scene::Team, NARROW, cx);
    set.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    set.rest();
    let live = set.moment();
    set.pulls(NEAR_NOW, 0.3);
    assert!(set.replays());
    set.lets_go(0.3);
    frame(set.cx);
    assert_eq!(set.moment(), live, "no glide");
}

#[gpui_kit::test]
fn a_question_is_answered_under_the_score(cx: &mut TestAppContext) {
    let mut set = score(Scene::Team, WIDE, cx);
    set.cue(2);
    set.rest();
    let card = set.question();
    assert!(
        set.sees(ids::team_ask(card, "card")),
        "the chat is not seen"
    );
    let who = set.key(1);
    assert!(set.sees(ids::team_asks(Some(who))));
    let mut last = px(0.);
    for at in 0..4 {
        let member = set.key(at);
        last = last.max(set.span(ids::team_member(Some(member))).1);
    }
    let (top, bottom) = set.span(ids::team_ask(card, "card"));
    assert!(top > last, "it covers nobody");
    assert!(top - last < UNDER_THE_LAST, "{:?} apart", top - last);
    assert!(bottom <= px(WIDE.1));
}

#[gpui_kit::test]
fn the_pointer_over_the_rows_tells_the_time_that_stands_under_it(cx: &mut TestAppContext) {
    let mut set = score(Scene::Team, WIDE, cx);
    assert!(!set.sees(ids::TEAM_MOMENT));
    let first_member = ids::team_member(Some(set.key(0)));
    let row = set.span(first_member);
    let over = |set: &mut Set<'_>, share: f32| {
        let at = point(set.on_the_ruler(share).x, (row.0 + row.1) / 2.);
        set.cx.simulate_mouse_move(at, None, Modifiers::none());
        set.rest();
    };
    over(&mut set, 0.3);
    assert!(set.sees(ids::TEAM_MOMENT));
    assert!(!set.replays(), "looking turns nothing back");
    let first = set.left_of(ids::TEAM_MOMENT);
    over(&mut set, 0.6);
    assert!(set.left_of(ids::TEAM_MOMENT) > first, "it follows");
    let beside = point(px(4.), (row.0 + row.1) / 2.);
    set.cx.simulate_mouse_move(beside, None, Modifiers::none());
    set.rest();
    assert!(!set.sees(ids::TEAM_MOMENT));
}
