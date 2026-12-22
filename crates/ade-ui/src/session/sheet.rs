use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Bounds, Div, Entity, Hsla, Pixels, SharedString, canvas, div, px};

use super::SessionView;
use crate::tokens::{Type, drop_to_baseline, face, sheet, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sheet {
    Annotated,
    Plain,
    Inner,
}

impl Sheet {
    pub(crate) fn of(room: Pixels) -> Self {
        if room >= sheet::ANNOTATED {
            Sheet::Annotated
        } else {
            Sheet::Plain
        }
    }

    pub(crate) fn annotated(self) -> bool {
        self == Sheet::Annotated
    }

    pub(crate) fn placed(self, sign: AnyElement) -> (Option<AnyElement>, Option<AnyElement>) {
        if self.annotated() {
            (Some(sign), None)
        } else {
            (None, Some(sign))
        }
    }

    pub(crate) fn text_left(self, room: Pixels) -> Pixels {
        match self {
            Sheet::Annotated => {
                let block = sheet::MARGIN + sheet::GAP + sheet::MEASURE;
                let free = (room - sheet::EDGE * 2. - block).max(px(0.));
                sheet::EDGE + free / 2. + sheet::MARGIN + sheet::GAP
            }
            Sheet::Plain => space::S8,
            Sheet::Inner => px(0.),
        }
    }

    pub(crate) fn measure(self, room: Pixels) -> Pixels {
        let free = match self {
            Sheet::Annotated => room - sheet::EDGE * 2. - sheet::MARGIN - sheet::GAP,
            Sheet::Plain => room - space::S8 - sheet::EDGE,
            Sheet::Inner => room,
        };
        free.min(sheet::MEASURE)
    }

    pub(crate) fn row(self, note: Option<AnyElement>, body: impl IntoElement) -> Div {
        match self {
            Sheet::Inner => div().w_full().child(body),
            Sheet::Plain => div()
                .w_full()
                .pl(space::S8)
                .pr(sheet::EDGE)
                .child(div().w_full().max_w(sheet::MEASURE).child(body)),
            Sheet::Annotated => div().w_full().px(sheet::EDGE).child(
                h_flex()
                    .w_full()
                    .max_w(sheet::MARGIN + sheet::GAP + sheet::MEASURE)
                    .mx_auto()
                    .items_start()
                    .gap(sheet::GAP)
                    .child(
                        h_flex()
                            .flex_none()
                            .w(sheet::MARGIN)
                            .justify_end()
                            .children(note),
                    )
                    .child(div().flex_1().min_w_0().child(body)),
            ),
        }
    }
}

pub(crate) fn note(text: impl Into<SharedString>, beside: Pixels, line: Pixels, ink: Hsla) -> Div {
    div()
        .min_w_0()
        .truncate()
        .type_note()
        .h(line)
        .line_height(line)
        .top(drop_to_baseline(face::NOTE, beside))
        .text_color(ink)
        .child(text.into())
}

pub(crate) fn rule(ink: Hsla) -> Div {
    div()
        .absolute()
        .top(space::S1)
        .bottom(space::S1)
        .left(-sheet::RULE_HANG)
        .w(sheet::RULE)
        .rounded_full()
        .bg(ink)
}

pub(super) fn measured(
    room: Rc<Cell<Pixels>>,
    side: fn(Bounds<Pixels>) -> Pixels,
    view: Entity<SessionView>,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let found = side(bounds);
            if room.replace(found) != found {
                window.defer(cx, move |_, cx| view.update(cx, |_, cx| cx.notify()));
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

impl SessionView {
    pub(super) fn sheet(&self) -> Sheet {
        Sheet::of(self.room.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_margin_goes_when_the_text_would_get_too_narrow() {
        assert_eq!(Sheet::of(px(1176.)), Sheet::Annotated);
        assert_eq!(Sheet::of(px(696.)), Sheet::Annotated);
        assert_eq!(Sheet::of(px(520.)), Sheet::Plain);
        assert!(!Sheet::Inner.annotated());
    }

    #[test]
    fn the_running_head_starts_where_the_text_starts() {
        let narrow = Sheet::of(px(696.));
        assert_eq!(
            narrow.text_left(px(696.)),
            sheet::EDGE + sheet::MARGIN + sheet::GAP
        );
        assert_eq!(Sheet::Plain.text_left(px(440.)), space::S8);
    }
}
