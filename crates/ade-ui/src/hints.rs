use std::time::Duration;

use gpui_kit::component::tooltip::TooltipDefaults;
use gpui_kit::prelude::*;
use gpui_kit::{App, DispatchPhase, MouseMoveEvent, canvas};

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
