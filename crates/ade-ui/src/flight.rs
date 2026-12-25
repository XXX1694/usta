use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    LayoutId, Pixels, Point, Window, deferred, div,
};

use crate::motion::{now, opened, words_shown};
use crate::tokens::motion::OPENS;

const OVER_THE_DIALOGS: usize = 20;

struct Flight {
    words: String,
    from: Point<Pixels>,
    since: Instant,
}

impl Global for Flight {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Air {
    from: Point<Pixels>,
    passed: Duration,
}

impl Air {
    pub(crate) fn ink_of_the_rest(self) -> f32 {
        words_shown(self.passed)
    }

    fn left(self) -> f32 {
        1.0 - opened(self.passed)
    }
}

pub(crate) fn begins(words: &str, from: Point<Pixels>, cx: &mut App) {
    if !cx.reduce_motion() {
        let since = now(cx);
        cx.set_global(Flight {
            words: words.to_owned(),
            from,
            since,
        });
    }
}

pub(crate) fn of(words: &str, cx: &App) -> Option<Air> {
    let flight = cx.try_global::<Flight>()?;
    let passed = now(cx).saturating_duration_since(flight.since);
    let flies = passed < OPENS && flight.words == words && !cx.reduce_motion();
    flies.then_some(Air {
        from: flight.from,
        passed,
    })
}

pub(crate) struct Flying {
    words: AnyElement,
    air: Air,
}

pub(crate) fn flying(words: impl IntoElement, air: Air) -> Flying {
    let words = deferred(div().w_full().child(words)).with_priority(OVER_THE_DIALOGS);
    Flying {
        words: words.into_any_element(),
        air,
    }
}

impl IntoElement for Flying {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Flying {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.words.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let away = (self.air.from - bounds.origin) * self.air.left();
        window.with_element_offset(away, |window| self.words.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.words.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, point, px};

    use super::*;

    #[gpui_kit::test]
    fn only_these_words_fly_and_only_until_they_are_there(cx: &mut TestAppContext) {
        let from = point(px(10.), px(20.));
        cx.update(|cx| begins("Split the bill", from, cx));
        let air = |words: &str, cx: &mut TestAppContext| cx.update(|cx| of(words, cx));
        let begun = air("Split the bill", cx).expect("it has just begun");
        assert_eq!((begun.from, begun.left()), (from, 1.0));
        assert_eq!(begun.ink_of_the_rest(), 0.0);
        assert_eq!(air("Something else", cx), None);
        cx.executor().advance_clock(OPENS / 2);
        assert!(air("Split the bill", cx).unwrap().left() < 0.2);
        cx.executor().advance_clock(OPENS / 2);
        assert_eq!(air("Split the bill", cx), None);
    }

    #[gpui_kit::test]
    fn nothing_flies_when_motion_is_reduced(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_reduce_motion(true);
            begins("Split the bill", point(px(1.), px(1.)), cx);
            assert_eq!(of("Split the bill", cx), None);
        });
    }
}
