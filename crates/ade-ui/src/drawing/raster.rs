use std::sync::Arc;

use ade_draw::Body;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Corners, DevicePixels, Div, Hsla, Pixels, RenderImage, SvgSize, Task,
    Window, canvas, div, size,
};

use super::laid::Sheet;
use super::plate::Plate;
use crate::look::{self, ActiveLook as _};
use crate::tokens::{radius, space};

const SHARPER: f32 = 1.35;
const LARGEST: f32 = 4096.0;

#[derive(Default)]
pub(super) struct Raster {
    image: Option<(f32, Arc<RenderImage>)>,
    wanted: Option<f32>,
    painting: Option<Task<()>>,
}

impl Raster {
    pub(super) fn forget(&mut self, cx: &mut App) {
        if let Some((_, image)) = self.image.take() {
            cx.drop_image(image, None);
        }
        self.wanted = None;
        self.painting = None;
    }

    pub(super) fn of(
        &mut self,
        sheet: &Sheet,
        scale: f32,
        window: &Window,
        cx: &mut Context<Plate>,
    ) -> Option<Arc<RenderImage>> {
        let wanted = wanted(sheet, scale * window.scale_factor())?;
        if self.wanted != Some(wanted) {
            self.wanted = Some(wanted);
            let painted = painted(sheet, wanted, cx)?;
            self.painting = Some(cx.spawn(async move |plate, cx| {
                let Some(image) = painted.await else {
                    return;
                };
                let _ = plate.update(cx, |plate, cx| {
                    plate.raster().take(wanted, image, cx);
                    cx.notify();
                });
            }));
        }
        self.image.as_ref().map(|(_, image)| Arc::clone(image))
    }

    pub(super) fn take(&mut self, scale: f32, image: Arc<RenderImage>, cx: &mut App) {
        if let Some((_, old)) = self.image.replace((scale, image)) {
            cx.drop_image(old, None);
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

pub(super) fn painted(
    sheet: &Sheet,
    scale: f32,
    cx: &App,
) -> Option<Task<Option<Arc<RenderImage>>>> {
    let Body::Picture(picture) = &sheet.drawing.body else {
        return None;
    };
    let (renderer, picture) = (cx.svg_renderer(), picture.clone());
    let side = |long: f32| DevicePixels((long * scale).ceil().max(1.0) as i32);
    let pixels = size(side(picture.width), side(picture.height));
    Some(cx.background_spawn(async move {
        let read = renderer.parse_svg(picture.svg.as_bytes());
        let drawn = read.and_then(|svg| renderer.render_parsed(&svg, SvgSize::Size(pixels)));
        match drawn {
            Ok(image) => Some(image),
            Err(error) => {
                tracing::warn!(%error, "a picture could not be drawn");
                None
            }
        }
    }))
}

pub(super) fn ground(cx: &App) -> Option<Hsla> {
    (!cx.look().is_dark).then(|| look::usual().ground.page)
}

pub(super) fn shown(image: Arc<RenderImage>, develop: f32, cx: &App) -> Div {
    let ground = div().absolute().inset_0().opacity(develop);
    let ground = match self::ground(cx) {
        Some(dark) => ground
            .top(-space::S2)
            .bottom(-space::S2)
            .left(-space::S2)
            .right(-space::S2)
            .p(space::S2)
            .rounded(radius::MD)
            .bg(dark),
        None => ground,
    };
    ground.child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| paint(&image, bounds, window),
        )
        .size_full(),
    )
}

pub(super) fn paint(image: &Arc<RenderImage>, bounds: Bounds<Pixels>, window: &mut Window) {
    let flat = Corners::default();
    let painted = window.paint_image(bounds, bounds, flat, Arc::clone(image), 0, false);
    if let Err(error) = painted {
        tracing::debug!(%error, "a picture was not painted");
    }
}
