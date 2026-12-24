use std::sync::Arc;

use ade_devices::live::Turn;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Corners, IntoElement, RenderImage, canvas};

use super::Shown;
use super::body::Family;
use super::draw::{Laid, Paints};
use crate::fill;
use crate::tokens::device;

#[derive(Clone)]
pub enum Print {
    Shown(Arc<Shown>),
    Image {
        image: Arc<RenderImage>,
        frame: usize,
    },
}

pub fn flat(
    platform: &str,
    size: Option<(u32, u32)>,
    print: Option<Print>,
    cx: &App,
) -> impl IntoElement + use<> {
    let family = Family::of(platform);
    let theme = cx.theme();
    let size = match (&print, size) {
        (Some(Print::Shown(shown)), _) => shown.size,
        (_, Some(size)) => size,
        _ => family.usual_size(),
    };
    let held = match &print {
        Some(Print::Shown(shown)) => shown.held,
        _ if family != Family::Page && size.0 > size.1 => Turn::Quarter,
        _ => Turn::Upright,
    };
    let body = family.body(size);
    let paints = Paints {
        behind: theme.background,
        bezel: fill::bezel(cx),
        mark: theme.input,
        outline: theme.input,
        thick: device::OUTLINE,
    };
    canvas(
        move |bounds, window, _| Laid::in_room(bounds, window.scale_factor(), &body, size, held),
        move |_, placed, window, _| {
            let Some(placed) = placed else {
                return;
            };
            match print {
                Some(Print::Shown(shown)) => shown.paint(placed.picture, window),
                Some(Print::Image { image, frame }) => {
                    let (at, corners) = (placed.picture, Corners::default());
                    if let Err(error) = window.paint_image(at, at, corners, image, frame, false) {
                        tracing::debug!(%error, "a still was not painted");
                    }
                }
                None => window.paint_quad(gpui_kit::fill(placed.picture, paints.bezel)),
            }
            placed.paint_body(&body, held, paints, window);
        },
    )
    .size_full()
}
