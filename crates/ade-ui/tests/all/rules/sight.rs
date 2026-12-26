use ade_project::knowledge::LONGEST_RULE;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::AnyInputState;
use gpui_kit::{Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, point, px, size};

use super::*;
use crate::support::pointer::bounds;

const BETWEEN_LINES: Pixels = px(30.);

impl Desk<'_> {
    fn stands_at(&mut self, id: &'static str) -> Bounds<Pixels> {
        bounds(self.cx, id).unwrap_or_else(|| panic!("{id} is not drawn"))
    }

    fn line_and_offset(&mut self) -> (f64, f64) {
        self.cx.update(|window, cx| {
            let Some(AnyInputState::Textarea(text)) = window.focused_input(cx) else {
                panic!("the keyboard is not on the rule");
            };
            let text = text.read(cx);
            let line = text.line_height().unwrap();
            (f64::from(f32::from(line)), text.scroll_y_f64())
        })
    }
}

#[gpui_kit::test]
fn what_is_wrong_with_a_long_rule_is_said_beside_its_whole_field(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.cx.simulate_resize(size(px(880.), px(640.)));
    let long = "не трогай эти файлы ".repeat(25);
    assert!(long.chars().count() > LONGEST_RULE);
    let message = desk.says(&long);
    for at in 0..5 {
        let said = format!("The step {at} is done.");
        let event = trace(&desk.session, TraceKind::Message, &said).finished();
        desk.hears(event);
    }
    let session = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.session().clone());
    desk.cx.update(|window, cx| {
        session.update(cx, |view, cx| view.makes_a_rule(message, "", window, cx));
    });
    desk.waits(message, is_open);
    let feed = desk.stands_at(ids::SESSION_TIMELINE);
    let field = desk.stands_at(ids::RULE_TEXT);
    assert!(field.top() >= feed.top(), "it opens in sight: {field:?}");
    session.update(desk.cx, |view, cx| view.jump_to_latest(cx));
    frame(desk.cx);
    let field = desk.stands_at(ids::RULE_TEXT);
    assert!(field.top() < feed.top(), "the end pushes it out: {field:?}");
    session.update(desk.cx, |view, cx| view.saves_the_rule(message, cx));
    for _ in 0..3 {
        frame(desk.cx);
    }
    let field = desk.stands_at(ids::RULE_TEXT);
    let fault = desk.stands_at(ids::RULE_FAILED);
    assert!(field.top() >= feed.top(), "{field:?} in {feed:?}");
    assert!(fault.bottom() <= feed.bottom(), "{fault:?} in {feed:?}");
}

#[gpui_kit::test]
fn the_field_of_a_rule_comes_to_rest_on_a_whole_line(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let message = desk.says(&"не трогай эти файлы ".repeat(40));
    desk.begins(message);
    desk.waits(message, is_open);
    let field = desk.stands_at(ids::RULE_TEXT);
    let (line, before) = desk.line_and_offset();
    let by = match before < 0. {
        true => BETWEEN_LINES,
        false => -BETWEEN_LINES,
    };
    desk.cx.simulate_event(ScrollEvent {
        position: field.center(),
        delta: ScrollDelta::Pixels(point(px(0.), by)),
        modifiers: Modifiers::none(),
        ..Default::default()
    });
    frame(desk.cx);
    later(desk.cx);
    frame(desk.cx);
    let (_, after) = desk.line_and_offset();
    assert_ne!(after, before, "the wheel turned the text");
    assert!((after / line).fract().abs() < 0.01, "{after} of {line}");
}
