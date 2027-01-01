use std::sync::Arc;

use ade_draw::Body;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Corners, DevicePixels, Div, Hsla, Pixels, RenderImage, SharedString,
    SvgSize, Task, Window, canvas, div, fill, size,
};

use super::laid::Sheet;
use super::plate::Plate;
use crate::look::{self, ActiveLook as _, Placed};
use crate::tokens::{radius, space};

const SHARPER: f32 = 1.35;
const LARGEST: f32 = 4096.0;

#[derive(Clone)]
pub(super) struct Painted {
    image: Arc<RenderImage>,
    ground: Option<Hsla>,
}

impl Painted {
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

pub(crate) fn judge(cx: &App) -> impl Fn(&str) -> Result<(), String> + Send + Sync + use<> {
    let renderer = cx.svg_renderer();
    move |svg| match renderer.parse_svg(svg.as_bytes()) {
        Ok(_) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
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
    let mut wanted = 1.0;
    while wanted * SHARPER < scale {
        wanted *= 2.0;
    }
    let widest = picture.width.max(picture.height).max(1.0);
    Some(wanted.max(scale.min(1.0)).min(LARGEST / widest))
}

type Developed = Task<Result<Painted, SharedString>>;

pub(super) fn painted(sheet: &Sheet, scale: f32, cx: &App) -> Option<Developed> {
    let Body::Picture(picture) = &sheet.drawing.body else {
        return None;
    };
    let (renderer, picture, look) = (cx.svg_renderer(), picture.clone(), cx.look().clone());
    let side = |long: f32| DevicePixels((long * scale).ceil().max(1.0) as i32);
    let pixels = size(side(picture.width), side(picture.height));
    Some(cx.background_spawn(async move {
        let Placed { picture, ground } = look::place(&look, picture);
        let read = renderer.parse_svg(picture.svg.as_bytes());
        let drawn = read.and_then(|svg| renderer.render_parsed(&svg, SvgSize::Size(pixels)));
        match drawn {
            Ok(image) => Ok(Painted { image, ground }),
            Err(error) => {
                tracing::warn!(%error, "a picture could not be drawn");
                Err(error.to_string().into())
            }
        }
    }))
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
mod tests;
