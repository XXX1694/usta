use std::sync::Arc;

use ade_draw::{Body, Picture};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Corners, DevicePixels, Div, Hsla, Pixels, RenderImage, SharedString,
    Size, Task, Window, canvas, div, fill, size,
};

use super::darkroom::{Darkroom, Undrawn};
use super::laid::Sheet;
use super::plate::Plate;
use crate::look::ActiveLook as _;
use crate::tokens::{radius, space};

const SHARPER: f32 = 1.35;
const LARGEST: f32 = 4096.0;
const SMALLEST: f32 = 0.125;

#[derive(Clone)]
pub(super) struct Painted {
    image: Arc<RenderImage>,
    ground: Option<Hsla>,
}

impl Painted {
    pub(super) fn new(image: Arc<RenderImage>, ground: Option<Hsla>) -> Self {
        Self { image, ground }
    }

    #[cfg(test)]
    pub(super) fn pixels(&self) -> Size<DevicePixels> {
        self.image.size(0)
    }

    pub(super) fn leave(self, cx: &mut App) {
        cx.drop_image(self.image, None);
    }

    pub(super) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let flat = Corners::default();
        let image = Arc::clone(&self.image);
        let painted = window.paint_image(bounds, bounds, flat, image, 0, false);
        if let Err(error) = painted {
            tracing::debug!(%error, "a picture was not painted");
        }
    }

    pub(super) fn paint_on_its_ground(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        if let Some(ground) = self.ground {
            window.paint_quad(fill(bounds, ground));
        }
        self.paint(bounds, window);
    }
}

#[derive(Default)]
pub(super) struct Raster {
    image: Option<Painted>,
    refused: Option<SharedString>,
    wanted: Option<(f32, u32)>,
    painting: Option<Task<()>>,
}

impl Raster {
    pub(super) fn forget(&mut self, cx: &mut App) {
        if let Some(image) = self.image.take() {
            image.leave(cx);
        }
        self.refused = None;
        self.wanted = None;
        self.painting = None;
    }

    pub(super) fn refused(&self) -> Option<SharedString> {
        self.refused.clone()
    }

    pub(super) fn recalls(&mut self, sheet: &Sheet, cx: &mut App) {
        let known = Darkroom::of(cx).known(sheet);
        self.refused = known.and_then(Result::err);
    }

    pub(super) fn of(
        &mut self,
        sheet: &Sheet,
        scale: f32,
        window: &Window,
        cx: &mut Context<Plate>,
    ) -> Option<Painted> {
        let scale = wanted(sheet, scale * window.scale_factor())?;
        let wanted = (scale, cx.look().revision);
        if self.wanted != Some(wanted) {
            self.wanted = Some(wanted);
            let painted = painted(sheet, scale, cx)?;
            self.painting = Some(cx.spawn(async move |plate, cx| {
                let painted = painted.await;
                let _ = plate.update(cx, |plate, cx| {
                    match painted {
                        Ok(image) => plate.raster().take(image, cx),
                        Err(why) => plate.raster().refused = Some(why),
                    }
                    cx.notify();
                });
            }));
        }
        self.image.clone()
    }

    fn take(&mut self, image: Painted, cx: &mut App) {
        if let Some(old) = self.image.replace(image) {
            old.leave(cx);
        }
    }
}

pub(super) fn wanted(sheet: &Sheet, scale: f32) -> Option<f32> {
    let Body::Picture(picture) = &sheet.drawing.body else {
        return None;
    };
    Some(sharp(picture, scale))
}

pub(super) fn sharp(picture: &Picture, scale: f32) -> f32 {
    let mut wanted = 1.0;
    while wanted * SHARPER < scale {
        wanted *= 2.0;
    }
    while wanted / 2.0 >= scale.max(SMALLEST) {
        wanted /= 2.0;
    }
    let widest = picture.width.max(picture.height).max(1.0);
    wanted.max(scale.min(1.0)).min(LARGEST / widest)
}

pub(super) type Developed = Task<Result<Painted, SharedString>>;

pub(super) fn drawn_before(sheet: &Sheet, cx: &mut App) -> Option<bool> {
    let known = Darkroom::of(cx).known(sheet)?;
    Some(known.is_ok())
}

pub(super) fn pixels(picture: &Picture, scale: f32) -> Size<DevicePixels> {
    let widest = picture.width.max(picture.height).max(1.0);
    let scale = scale.min(LARGEST / widest);
    let side = |long: f32| DevicePixels((long * scale).ceil().max(1.0) as i32);
    size(side(picture.width), side(picture.height))
}

pub(super) fn area(size: Size<DevicePixels>) -> u64 {
    let side = |long: DevicePixels| u64::from(long.0.max(0).unsigned_abs());
    side(size.width) * side(size.height)
}

pub(super) fn within(asked: Size<DevicePixels>, most: u64) -> Size<DevicePixels> {
    let whole = area(asked);
    if whole <= most {
        return asked;
    }
    let share = (most as f64 / whole as f64).sqrt();
    let side = |long: DevicePixels| DevicePixels(((f64::from(long.0) * share) as i32).max(1));
    size(side(asked.width), side(asked.height))
}

pub(super) fn painted(sheet: &Sheet, scale: f32, cx: &mut App) -> Option<Developed> {
    let Body::Picture(picture) = &sheet.drawing.body else {
        return None;
    };
    let (room, picture, look) = (Darkroom::of(cx), picture.clone(), cx.look().clone());
    let pixels = pixels(&picture, scale);
    Some(cx.background_spawn(async move {
        loop {
            match room.develop(&look, picture.clone(), pixels) {
                Ok(painted) => return Ok(painted),
                Err(Undrawn::Refused(why)) => return Err(why),
                Err(Undrawn::Waits) => room.free().await,
            }
        }
    }))
}

pub(super) fn tried(sheet: &Sheet, cx: &mut App) -> Option<Task<bool>> {
    let Body::Picture(picture) = &sheet.drawing.body else {
        return None;
    };
    let (room, picture, look) = (Darkroom::of(cx), picture.clone(), cx.look().clone());
    let pixels = pixels(&picture, 1.0);
    Some(cx.background_spawn(async move { room.develop(&look, picture, pixels).is_ok() }))
}

pub(super) fn shown(painted: Painted, develop: f32) -> Div {
    let plate = div().absolute().inset_0().opacity(develop);
    let plate = match painted.ground {
        Some(dark) => plate
            .top(-space::S2)
            .bottom(-space::S2)
            .left(-space::S2)
            .right(-space::S2)
            .p(space::S2)
            .rounded(radius::MD)
            .bg(dark),
        None => plate,
    };
    let paints = move |bounds, (), window: &mut Window, _: &mut App| painted.paint(bounds, window);
    plate.child(canvas(|_, _, _| (), paints).size_full())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_picture_is_painted_no_larger_than_it_is_shown() {
        let painted = |width: f32, shown: f32| {
            let picture = Picture {
                svg: String::new(),
                width,
                height: width * 0.6,
            };
            sharp(&picture, shown) * width
        };
        assert_eq!(painted(600.0, 2.0), 1200.0);
        assert_eq!(painted(600.0, 0.7), 600.0);
        assert_eq!(painted(1200.0, 1.0), 1200.0);
        assert_eq!(painted(4000.0, 0.3), 2000.0);
        assert_eq!(painted(4000.0, 0.01), 500.0);
        assert_eq!(painted(600.0, 40.0), 4096.0);
    }
}
