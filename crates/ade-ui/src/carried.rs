use gpui_kit::{App, DragMoveEvent, ExternalPaths, PlatformInput, Window};

pub(crate) fn wakes_the_pointer(
    moved: &DragMoveEvent<ExternalPaths>,
    window: &mut Window,
    cx: &mut App,
) {
    if !window.last_input_was_keyboard() {
        return;
    }
    let moved = moved.event.clone();
    window.defer(cx, move |window, cx| {
        window.dispatch_event(PlatformInput::MouseMove(moved), cx);
    });
}
