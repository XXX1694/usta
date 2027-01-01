use std::cell::Cell;
use std::rc::Rc;

use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Div, ElementId, FocusHandle, Hsla, KeyDownEvent, Pixels, ScrollHandle,
    TestSupportExt, div, point, px,
};

use crate::tokens::{radius, size};

#[derive(Clone)]
pub(crate) struct Reading {
    pub focus: FocusHandle,
    scroll: ScrollHandle,
    wheeled: Rc<Cell<Pixels>>,
}

impl Reading {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            scroll: ScrollHandle::new(),
            wheeled: Rc::default(),
        }
    }

    pub(crate) fn shows(&self, place: Bounds<Pixels>) -> bool {
        let under = place.bottom() - self.scroll.bounds().bottom();
        if under <= px(0.) {
            return false;
        }
        let at = self.scroll.offset();
        let lowest = -self.scroll.max_offset().y;
        self.scroll
            .set_offset(point(at.x, (at.y - under).max(lowest)));
        true
    }
}

pub(crate) fn to_the_end(lines: usize) -> String {
    say::session::scroll_for_the_rest(lines)
}

fn scrolled(key: &str, scroll: &ScrollHandle, offset: Pixels) -> bool {
    let room = scroll.bounds().size.height;
    let lowest = -scroll.max_offset().y;
    let at = scroll.offset();
    let to = match key {
        "up" => at.y + offset,
        "down" => at.y - offset,
        "pageup" => at.y + room,
        "pagedown" => at.y - room,
        "home" => px(0.),
        "end" => lowest,
        _ => return false,
    };
    scroll.set_offset(point(at.x, to.clamp(lowest, px(0.))));
    true
}

pub(crate) fn reader(
    id: ElementId,
    (reading, takes_keys): (&Reading, bool),
    room: Pixels,
    surface: Hsla,
    content: impl IntoElement,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let ring = theme.ring;
    let scroll = reading.scroll.clone();
    let (wheeled, seen) = (reading.scroll.clone(), reading.wheeled.clone());
    let area = div()
        .id(id)
        .w_full()
        .max_h(room)
        .overflow_y_scroll()
        .track_scroll(&reading.scroll)
        .child(content)
        .test_support();
    div()
        .relative()
        .w_full()
        .rounded(radius::LG)
        .overflow_hidden()
        .border_1()
        .border_color(surface)
        .bg(surface)
        .when(takes_keys, |frame| {
            frame
                .track_focus(&reading.focus)
                .focus(move |style| style.border_color(ring))
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if scrolled(&event.keystroke.key, &scroll, (size::CODE_LINE * 3.).px()) {
                cx.stop_propagation();
                window.refresh();
            }
        })
        .on_scroll(move |_, _, cx| {
            let at = wheeled.offset().y;
            if seen.replace(at) != at {
                cx.stop_propagation();
            }
        })
        .child(area)
        .vertical_scrollbar(&reading.scroll)
}
