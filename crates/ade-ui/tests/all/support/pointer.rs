use std::path::PathBuf;

use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Bounds, ElementId, ExternalPaths, FileDropEvent, Modifiers, MouseButton, MouseDownEvent,
    MouseUpEvent, Pixels, Point, VisualTestContext, point, px,
};

use super::frame;

pub fn bounds(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Option<Bounds<Pixels>> {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).map(|found| found.bounds()))
}

pub fn click_on(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    frame(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frame(cx);
}

pub fn carry(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(from, None, none);
    frame(cx);
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    let near = from + point(px(12.), px(4.));
    for at in [near, to, to + point(px(1.), px(1.))] {
        cx.simulate_mouse_move(at, MouseButton::Left, none);
        frame(cx);
    }
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    frame(cx);
}

pub fn click_twice(cx: &mut VisualTestContext, at: Point<Pixels>) {
    let modifiers = Modifiers::default();
    let button = MouseButton::Left;
    for click_count in [1, 2] {
        cx.simulate_event(MouseDownEvent {
            button,
            position: at,
            modifiers,
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            button,
            position: at,
            modifiers,
            click_count,
        });
    }
    frame(cx);
}

pub fn shared_spot(above: Bounds<Pixels>, below: Bounds<Pixels>) -> Option<Point<Pixels>> {
    let both = above.intersect(&below);
    (both.size.width > px(4.) && both.size.height > px(4.)).then(|| both.center())
}

pub fn drop_on(cx: &mut VisualTestContext, target: impl Into<ElementId>, paths: Vec<PathBuf>) {
    let target = target.into();
    let spot = cx.update(|window, _| window.find(target).bounds().center());
    cx.simulate_event(FileDropEvent::Entered {
        position: spot,
        paths: ExternalPaths(paths.into()),
    });
    cx.simulate_event(FileDropEvent::Pending { position: spot });
    cx.simulate_event(FileDropEvent::Submit { position: spot });
}
