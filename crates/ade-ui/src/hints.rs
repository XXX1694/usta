use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::tooltip::TooltipDefaults;
use gpui_kit::prelude::*;
use gpui_kit::{App, DispatchPhase, Entity, MouseMoveEvent, canvas};

const NOT_ASKED_FOR: Duration = Duration::from_secs(24 * 60 * 60);

pub(crate) fn wait_for_the_pointer(cx: &mut App) {
    TooltipDefaults::new()
        .with_show_delay(NOT_ASKED_FOR)
        .install(cx);
}

pub(crate) fn follow_the_pointer() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |_, (), window, _| {
            window.on_mouse_event(|_: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    TooltipDefaults::new().install(cx);
                    cx.defer(wait_for_the_pointer);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

pub(crate) struct Stirred<K>(Rc<Cell<Option<K>>>);

impl<K> Default for Stirred<K> {
    fn default() -> Self {
        Self(Rc::new(Cell::new(None)))
    }
}

impl<K: Copy + PartialEq + 'static> Stirred<K> {
    pub(crate) fn since(&self, shown: K) -> bool {
        self.0.get() == Some(shown)
    }

    pub(crate) fn watch<V: 'static>(
        &self,
        shown: K,
        view: Entity<V>,
    ) -> impl IntoElement + use<K, V> {
        let moved = Rc::clone(&self.0);
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                if moved.get() == Some(shown) {
                    return;
                }
                window.on_mouse_event(move |_: &MouseMoveEvent, phase, _, cx| {
                    let is_news = phase == DispatchPhase::Bubble && moved.get() != Some(shown);
                    if is_news {
                        moved.set(Some(shown));
                        view.update(cx, |_, cx| cx.notify());
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}
