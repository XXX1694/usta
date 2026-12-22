use std::sync::{Arc, Mutex, PoisonError};

use ade_devices::live::{Act, Hand, Phase, Place, Roll, Touch, Wheel};
use ade_mcp::ScreenView;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Bounds, Context, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point,
    RenderImage, ScrollEvent, Task, Window, canvas, div, px,
};

use super::Panel;
use crate::ids;
use crate::toasts::{self, Toast};

const LOST: &str = "The touch did not reach the device";
const LINE: f32 = 20.0;

#[derive(Default)]
pub(super) struct Gesture {
    area: Mutex<Option<Bounds<Pixels>>>,
}

impl Gesture {
    fn at(&self, image: (f32, f32), position: Point<Pixels>, clamped: bool) -> Option<Place> {
        let area = (*lock(&self.area))?;
        share(area, image, position, clamped).map(|(x, y)| Place::new(x, y))
    }

    fn size(&self, image: (f32, f32)) -> Option<(f32, f32)> {
        let shown = content((*lock(&self.area))?, image).size;
        let size = (shown.width.as_f32(), shown.height.as_f32());
        (size.0 > 0.0 && size.1 > 0.0).then_some(size)
    }
}

pub(super) fn layer(
    index: usize,
    view: ScreenView,
    picture: &Arc<RenderImage>,
    gesture: Arc<Gesture>,
) -> AnyElement {
    let size = picture.size(0);
    let image = (size.width.0 as f32, size.height.0 as f32);
    let measured = Arc::clone(&gesture);
    let pressing = Arc::clone(&gesture);
    let releasing = Arc::clone(&gesture);
    let lifted = view.clone();
    let pressed = view.clone();
    div()
        .id(ids::preview_touch(index))
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .cursor_pointer()
        .child(
            canvas(
                move |bounds, _, _| *lock(&measured.area) = Some(bounds),
                |_, (), _, _| {},
            )
            .size_full(),
        )
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, _| {
            if let Some(at) = pressing.at(image, event.position, false) {
                let touch = Touch::one(Phase::Down, at);
                pressed.live().hand().send(Act::Touch(touch));
            }
        })
        .on_mouse_up(MouseButton::Left, move |event: &MouseUpEvent, _, _| {
            if let Some(at) = releasing.at(image, event.position, true) {
                let touch = Touch::one(Phase::Up, at);
                lifted.live().hand().send(Act::Touch(touch));
            }
        })
        .on_scroll(move |event: &ScrollEvent, _, cx| {
            let place = gesture.at(image, event.position, true);
            let Some((at, size)) = place.zip(gesture.size(image)) else {
                return;
            };
            cx.stop_propagation();
            let moved = event.delta.pixel_delta(px(LINE));
            view.live().hand().send(Act::Wheel(Wheel {
                at,
                by: (moved.x.as_f32() / size.0, moved.y.as_f32() / size.1),
                roll: Roll::Notch,
            }));
        })
        .into_any_element()
}

pub(super) fn say_trouble(hand: &Hand, window: &Window, cx: &Context<Panel>) -> Task<()> {
    let mut trouble = hand.trouble();
    cx.spawn_in(window, async move |this, cx| {
        let mut said = None;
        while trouble.changed().await.is_ok() {
            let why = trouble.borrow_and_update().clone();
            let shown = this.update_in(cx, |_, window, cx| {
                if let Some(why) = why.filter(|why| said.as_ref() != Some(why)) {
                    let message =
                        format!("Restart the device, then touch the preview again. {why}");
                    let toast = Toast::error(message)
                        .title(LOST)
                        .key(ids::PREVIEW_TOUCH_LOST);
                    toasts::push(toast, window, cx);
                    said = Some(why);
                }
                cx.notify();
            });
            if shown.is_err() {
                return;
            }
        }
    })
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
