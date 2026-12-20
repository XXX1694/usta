use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ade_mcp::ScreenView;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, DispatchPhase, MouseButton, MouseDownEvent, MouseUpEvent, Pixels,
    Point, RenderImage, ScrollEvent, Window, canvas, px,
};

const STILL: f32 = 0.015;
const SCROLL_PAUSE: Duration = Duration::from_millis(140);
const LINE: f32 = 20.0;
const REACH: f32 = 0.4;

#[derive(Default)]
pub(super) struct Gesture {
    pressed: Mutex<Option<(f32, f32)>>,
    scrolled: Mutex<f32>,
    pending: AtomicBool,
}

pub(super) fn layer(
    view: ScreenView,
    picture: &Arc<RenderImage>,
    gesture: Arc<Gesture>,
) -> AnyElement {
    let size = picture.size(0);
    let image = (size.width.0 as f32, size.height.0 as f32);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| listen(bounds, image, view, gesture, window),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

fn listen(
    bounds: Bounds<Pixels>,
    image: (f32, f32),
    view: ScreenView,
    gesture: Arc<Gesture>,
    window: &mut Window,
) {
    let pressing = Arc::clone(&gesture);
    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, _| {
        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
            return;
        }
        if let Some(at) = share(bounds, image, event.position, false) {
            *lock(&pressing.pressed) = Some(at);
        }
    });
    let releasing = Arc::clone(&gesture);
    let lifted = view.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
            return;
        }
        let Some(from) = lock(&releasing.pressed).take() else {
            return;
        };
        let Some(to) = share(bounds, image, event.position, true) else {
            return;
        };
        let view = lifted.clone();
        let still = (to.0 - from.0).abs() < STILL && (to.1 - from.1).abs() < STILL;
        send(cx, move || {
            if still {
                view.touch(from)
            } else {
                view.drag(from, to)
            }
        });
    });
    window.on_mouse_event(move |event: &ScrollEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble || share(bounds, image, event.position, false).is_none() {
            return;
        }
        let height = content(bounds, image).size.height.as_f32();
        if height <= 0.0 {
            return;
        }
        let moved = event.delta.pixel_delta(px(LINE)).y.as_f32() / height;
        *lock(&gesture.scrolled) += moved;
        if gesture.pending.swap(true, Ordering::SeqCst) {
            return;
        }
        let waiting = Arc::clone(&gesture);
        let view = view.clone();
        let executor = cx.background_executor().clone();
        cx.background_spawn(async move {
            executor.timer(SCROLL_PAUSE).await;
            let moved = std::mem::take(&mut *lock(&waiting.scrolled)).clamp(-REACH, REACH);
            waiting.pending.store(false, Ordering::SeqCst);
            if moved.abs() >= STILL {
                report(view.drag((0.5, 0.5), (0.5, 0.5 + moved)));
            }
        })
        .detach();
    });
}

fn send(cx: &mut App, act: impl FnOnce() -> Result<(), String> + Send + 'static) {
    cx.background_spawn(async move { report(act()) }).detach();
}

fn report(done: Result<(), String>) {
    if let Err(error) = done {
        tracing::warn!(%error, "the preview could not pass a touch to the device");
    }
}

fn lock<T>(held: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

fn content(bounds: Bounds<Pixels>, image: (f32, f32)) -> Bounds<Pixels> {
    let (width, height) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
    if image.0 <= 0.0 || image.1 <= 0.0 {
        return bounds;
    }
    let scale = (width / image.0).min(height / image.1);
    let (shown_width, shown_height) = (image.0 * scale, image.1 * scale);
    Bounds::new(
        Point::new(
            bounds.origin.x + px((width - shown_width) / 2.0),
            bounds.origin.y + px((height - shown_height) / 2.0),
        ),
        gpui_kit::size(px(shown_width), px(shown_height)),
    )
}

pub(super) fn share(
    bounds: Bounds<Pixels>,
    image: (f32, f32),
    at: Point<Pixels>,
    clamped: bool,
) -> Option<(f32, f32)> {
    let shown = content(bounds, image);
    let (width, height) = (shown.size.width.as_f32(), shown.size.height.as_f32());
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let across = (at.x - shown.origin.x).as_f32() / width;
    let down = (at.y - shown.origin.y).as_f32() / height;
    let inside = (0.0..=1.0).contains(&across) && (0.0..=1.0).contains(&down);
    match (inside, clamped) {
        (true, _) => Some((across, down)),
        (false, true) => Some((across.clamp(0.0, 1.0), down.clamp(0.0, 1.0))),
        (false, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Bounds, Point, px, size};

    use super::share;

    #[test]
    fn a_click_maps_onto_the_letterboxed_phone_picture() {
        let bounds = Bounds::new(Point::new(px(100.0), px(0.0)), size(px(400.0), px(400.0)));
        let phone = (100.0, 200.0);
        assert_eq!(
            share(bounds, phone, Point::new(px(300.0), px(200.0)), false),
            Some((0.5, 0.5))
        );
        assert_eq!(
            share(bounds, phone, Point::new(px(200.0), px(0.0)), false),
            Some((0.0, 0.0))
        );
        assert_eq!(
            share(bounds, phone, Point::new(px(120.0), px(200.0)), false),
            None
        );
        assert_eq!(
            share(bounds, phone, Point::new(px(120.0), px(200.0)), true),
            Some((0.0, 0.5))
        );
    }
}
