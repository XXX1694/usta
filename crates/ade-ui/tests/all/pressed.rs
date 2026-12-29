use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession};
use ade_ui::look::{ActiveLook as _, Material};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Background, ElementId, Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, point, px, size,
};

use crate::support::history::{history, id, show_commits, told, wait_for_commits};
use crate::support::kept::call_the_projects;
use crate::support::pointer::{goes_down, ground_on_top, is_let_go, points_at, stands_pressed};
use crate::support::repo::Repo;
use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, project, session};

const SETTLED: usize = 60;
const A_MOMENT: usize = 2;

struct Desk<'a> {
    rests: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> (Entity<Shell>, Desk<'_>) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let rests = session(&harbor, "Currency picker", AgentStatus::Idle);
    let other = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(rests.clone())),
        BusEvent::Session(Arc::new(other)),
    ];
    feed(&shell, cx, events);
    pass(SETTLED, cx);
    (shell, Desk { rests, cx })
}

impl Desk<'_> {
    fn middle(&mut self, id: impl Into<ElementId>) -> Point<Pixels> {
        let id = id.into();
        self.cx
            .update(|window, _| window.find(id).bounds().center())
    }

    fn is_pressed(&mut self, at: Point<Pixels>) -> bool {
        stands_pressed(self.cx, at)
    }

    fn hovered(&mut self, at: Point<Pixels>) -> f32 {
        self.cx.update(|window, cx| {
            let whole = cx.look().glass.plate;
            let at = at.scale(window.scale_factor());
            let painted = window.painted_quads().into_iter();
            let under = painted
                .filter(|quad| quad.bounds.contains(&at) && quad.content_mask.bounds.contains(&at));
            let fills = under.filter_map(|quad| quad.background.as_solid());
            let own = fills.filter(|fill| fill.a > 0. && fill.opacity(0.) == whole.opacity(0.));
            own.map(|fill| fill.a / whole.a).fold(0., f32::max)
        })
    }

    fn points_at(&mut self, at: Point<Pixels>) {
        self.cx.simulate_mouse_move(at, None, Modifiers::default());
        frame(self.cx);
    }

    fn answers_the_press_in_its_frame(&mut self, row: impl Into<ElementId>) {
        let at = self.middle(row);
        self.cx.simulate_mouse_move(at, None, Modifiers::default());
        frame(self.cx);
        assert!(!self.is_pressed(at), "a pointer alone presses nothing");
        self.cx
            .simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        frame(self.cx);
        assert!(
            self.is_pressed(at),
            "the row answers before the button is let go"
        );
        let away = at + point(px(0.), px(300.));
        self.cx
            .simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
        self.cx
            .simulate_mouse_up(away, MouseButton::Left, Modifiers::default());
        frame(self.cx);
        assert!(!self.is_pressed(at), "and lets go with the button");
    }
}

#[gpui_kit::test]
fn a_row_of_the_list_answers_a_press_in_its_frame(cx: &mut TestAppContext) {
    let (_shell, mut desk) = desk(cx);
    let row = ids::pill(desk.rests.id);
    desk.answers_the_press_in_its_frame(row);
}

#[gpui_kit::test]
fn a_row_of_home_answers_a_press_in_its_frame(cx: &mut TestAppContext) {
    let (_shell, mut desk) = desk(cx);
    let row = ids::home_card(desk.rests.id);
    desk.answers_the_press_in_its_frame(row);
}

#[gpui_kit::test]
fn a_press_is_answered_under_reduced_motion_too(cx: &mut TestAppContext) {
    let (_shell, mut desk) = desk(cx);
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    frame(desk.cx);
    let row = ids::pill(desk.rests.id);
    desk.answers_the_press_in_its_frame(row);
}

#[gpui_kit::test]
fn a_pointer_that_turns_back_does_not_make_the_fill_jump(cx: &mut TestAppContext) {
    let (_shell, mut desk) = desk(cx);
    let at = desk.middle(ids::pill(desk.rests.id));
    let away = at + point(px(0.), px(300.));
    desk.points_at(at);
    pass(A_MOMENT, desk.cx);
    let reached = desk.hovered(at);
    assert!(reached > 0.4 && reached < 0.75, "on its way: {reached}");

    desk.points_at(away);
    let left = desk.hovered(at);
    assert!(
        (left - reached).abs() < 0.01,
        "it goes from where it is: {left}"
    );
    pass(A_MOMENT, desk.cx);
    let fading = desk.hovered(at);
    assert!(fading < left && fading > 0., "{fading}");

    desk.points_at(at);
    let back = desk.hovered(at);
    assert!(
        (back - fading).abs() < 0.01,
        "and comes back from there: {back}"
    );
    pass(SETTLED, desk.cx);
    assert!((desk.hovered(at) - 1.).abs() < 0.01);
    assert_eq!(
        pass(SETTLED, desk.cx),
        0,
        "a fill that stands asks for nothing"
    );
}

#[gpui_kit::test]
fn a_row_of_the_tree_of_commits_answers_a_press_in_its_frame(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let repo = Repo::new();
    repo.write("src/total.rs", "fn total() {}\n");
    repo.commit_all("feat: count the basket");
    let _told = told(&shell, repo, cx);
    show_commits(&shell, cx);
    wait_for_commits(&shell, 2, cx);
    let read = history(&shell, cx).unwrap();
    let row = ids::commit(id(&read, 1));
    let at = cx.update(|window, _| window.find(row).bounds().center());
    points_at(cx, at);
    assert!(!stands_pressed(cx, at), "a pointer alone presses nothing");
    goes_down(cx, at);
    assert!(
        stands_pressed(cx, at),
        "the commit answers before the button is let go"
    );
    let away = at + point(px(600.), px(0.));
    cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    is_let_go(cx, away);
    assert!(!stands_pressed(cx, at), "and lets go with the button");
}

#[gpui_kit::test]
fn the_plate_of_the_three_dots_follows_the_press_of_its_row(cx: &mut TestAppContext) {
    let (shell, mut desk) = desk(cx);
    let pressed = desk.cx.update(|_, cx| {
        let glass = cx.look().glass;
        Background::from(glass.beneath(glass.plate_down, Material::Chrome))
    });
    call_the_projects(&shell, desk.cx);
    let at = desk.middle(ids::sidebar_session(desk.rests.id));
    points_at(desk.cx, at);
    pass(SETTLED, desk.cx);
    let dots = ids::session_more("sidebar", desk.rests.id);
    let dots = desk.cx.update(|window, _| window.find(dots).bounds());
    let plate = point(dots.left() - px(2.), dots.center().y);
    assert_ne!(ground_on_top(desk.cx, plate), Some(pressed), "at rest");
    goes_down(desk.cx, at);
    let under_the_dots = ground_on_top(desk.cx, plate);
    let away = at + point(px(0.), px(300.));
    desk.cx
        .simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    is_let_go(desk.cx, away);
    assert_eq!(
        under_the_dots,
        Some(pressed),
        "no dark square on a pressed row"
    );
}
