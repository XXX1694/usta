use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::component::ActiveTheme;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Background, ElementId, Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, point, px,
};

use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, project, session};

const SETTLED: usize = 60;
const HALF: f32 = 0.5;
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
        self.cx.update(|window, cx| {
            let pressed = Background::from(cx.theme().button_active);
            let at = at.scale(window.scale_factor());
            let painted = window.painted_quads().into_iter();
            let mut under = painted
                .filter(|quad| quad.bounds.contains(&at) && quad.content_mask.bounds.contains(&at));
            under.any(|quad| quad.background == pressed)
        })
    }

    fn hovered(&mut self, at: Point<Pixels>) -> f32 {
        self.cx.update(|window, cx| {
            let whole = cx.theme().list_hover;
            let at = at.scale(window.scale_factor());
            let painted = window.painted_quads().into_iter();
            let under = painted
                .filter(|quad| quad.bounds.contains(&at) && quad.content_mask.bounds.contains(&at));
            let fills = under.filter_map(|quad| quad.background.as_solid());
            let own = fills.filter(|fill| fill.a > 0. && fill.opacity(0.) == whole.opacity(0.));
            own.map(|fill| fill.a / (whole.a * HALF)).fold(0., f32::max)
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
    let row = ids::sidebar_session(desk.rests.id);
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
    let row = ids::sidebar_session(desk.rests.id);
    desk.answers_the_press_in_its_frame(row);
}

#[gpui_kit::test]
fn a_pointer_that_turns_back_does_not_make_the_fill_jump(cx: &mut TestAppContext) {
    let (_shell, mut desk) = desk(cx);
    let at = desk.middle(ids::sidebar_session(desk.rests.id));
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
