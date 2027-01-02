use std::cell::RefCell;
use std::rc::Rc;

use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Div, Pixels, TestSupportExt, canvas, div, fill, point, size};

use crate::ids;
use crate::tokens::{Type, size as letter, space};

#[derive(Clone, Default)]
pub(super) struct Parts(Rc<RefCell<Vec<Bounds<Pixels>>>>);

impl Parts {
    pub(super) fn part(&self, part: impl IntoElement) -> Div {
        let drawn = self.0.clone();
        div().relative().w_full().child(part).child(
            canvas(
                move |bounds, _, _| drawn.borrow_mut().push(bounds),
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }

    pub(super) fn end_on_a_whole_one(&self, is_cut: bool, cx: &App) -> impl IntoElement + use<> {
        let drawn = self.0.clone();
        let ground = cx.theme().popover;
        canvas(
            move |bounds, _, _| {
                let parts = drawn.take();
                is_cut.then(|| cut(&parts, bounds)).flatten()
            },
            move |bounds, from, window, _| {
                let Some(from) = from else {
                    return;
                };
                let covered = size(bounds.size.width, bounds.bottom() - from);
                let at = point(bounds.left(), from);
                window.paint_quad(fill(Bounds::new(at, covered), ground));
            },
        )
        .absolute()
        .inset_0()
    }
}

fn room_for_the_note() -> Pixels {
    letter::META_LINE + space::S2
}

pub(super) fn more_below(cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    div()
        .id(ids::BACK_MORE_BELOW)
        .absolute()
        .bottom_0()
        .w_full()
        .h(room_for_the_note())
        .bg(theme.popover)
        .type_meta()
        .text_color(theme.muted_foreground)
        .child(say::back::more_below())
        .test_support()
}

fn cut(parts: &[Bounds<Pixels>], seen: Bounds<Pixels>) -> Option<Pixels> {
    let foot = seen.bottom() - room_for_the_note();
    let tops = parts
        .iter()
        .filter(|part| part.top() < seen.bottom() && part.bottom() > foot)
        .map(|part| part.top());
    tops.reduce(Pixels::min).filter(|top| *top > seen.top())
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    fn part(top: f32, tall: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(top)), size(px(300.), px(tall)))
    }

    #[test]
    fn a_row_that_touches_the_edge_is_left_out_whole() {
        let parts = [part(0., 44.), part(48., 22.), part(74., 22.)];
        let ends = |tall: f32| cut(&parts, part(0., tall + f32::from(room_for_the_note())));
        assert_eq!(ends(96.), None);
        assert_eq!(ends(95.), Some(px(74.)));
        assert_eq!(ends(69.), Some(px(48.)));
        assert_eq!(ends(30.), None);
    }
}
