use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, Pixels, SharedString, canvas, div, px};

use super::SessionView;
use crate::tokens::{Type, drop_to_baseline, face, sheet, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sheet {
    Annotated(Margin),
    Plain,
    Inner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Margin {
    Narrow,
    Wide,
}

impl Margin {
    fn width(self) -> Pixels {
        match self {
            Margin::Narrow => sheet::MARGIN,
            Margin::Wide => sheet::MARGIN_WIDE,
        }
    }
}

impl Sheet {
    pub(crate) fn of(room: Pixels) -> Self {
        if room >= sheet::WIDE {
            Sheet::Annotated(Margin::Wide)
        } else if room >= sheet::ANNOTATED {
            Sheet::Annotated(Margin::Narrow)
        } else {
            Sheet::Plain
        }
    }

    pub(crate) fn annotated(self) -> bool {
        matches!(self, Sheet::Annotated(_))
    }

    pub(crate) fn text_left(self, room: Pixels) -> Pixels {
        match self {
            Sheet::Annotated(margin) => {
                let block = margin.width() + sheet::GAP + sheet::MEASURE;
                let free = (room - sheet::EDGE * 2. - block).max(px(0.));
                sheet::EDGE + free / 2. + margin.width() + sheet::GAP
            }
            Sheet::Plain => space::S8,
            Sheet::Inner => px(0.),
        }
    }

    pub(crate) fn row(self, note: Option<AnyElement>, body: impl IntoElement) -> Div {
        match self {
            Sheet::Inner => div().w_full().child(body),
            Sheet::Plain => div()
                .w_full()
                .pl(space::S8)
                .pr(sheet::EDGE)
                .child(div().w_full().max_w(sheet::MEASURE).child(body)),
            Sheet::Annotated(margin) => div().w_full().px(sheet::EDGE).child(
                h_flex()
                    .w_full()
                    .max_w(margin.width() + sheet::GAP + sheet::MEASURE)
                    .mx_auto()
                    .items_start()
                    .gap(sheet::GAP)
                    .child(
                        h_flex()
                            .flex_none()
                            .w(margin.width())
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

pub(crate) fn hung(mark: impl IntoElement, line: Pixels) -> Div {
    h_flex()
        .absolute()
        .top_0()
        .left(-sheet::GAP)
        .w(sheet::GAP - space::S1)
        .h(line)
        .justify_center()
        .child(mark)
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

pub(super) fn measured(room: Rc<Cell<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let before = room.replace(bounds.size.width);
            if before != bounds.size.width {
                window.refresh();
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

pub(crate) fn quiet_ink(cx: &App) -> Hsla {
    cx.theme().muted_foreground
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_margin_goes_when_the_text_would_get_too_narrow() {
        assert_eq!(Sheet::of(px(1176.)), Sheet::Annotated(Margin::Wide));
        assert_eq!(Sheet::of(px(696.)), Sheet::Annotated(Margin::Narrow));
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
