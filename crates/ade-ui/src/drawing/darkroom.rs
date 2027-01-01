use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ade_draw::picture::{self, Refusal, Sight};
use ade_draw::{Body, Picture};
use gpui_kit::{App, DevicePixels, Global, RenderImage, SharedString, Size, SvgRenderer, SvgSize};

use super::laid::Sheet;
use super::raster::{Painted, pixels, sharp};
use super::trial::{Slow, Trial};
use crate::look::{self, Look, Placed};
use crate::tokens::drawing::ROOMS;

pub(super) const PATIENCE: Duration = Duration::from_secs(4);
const DENSEST: f32 = 2.0;
const REMEMBERED: usize = 512;
const HELD: &str =
    "another picture that takes too long is still being drawn, so this one was not tried";
const FAINT: u8 = 16;
const APART: u32 = 32;

type Proof = Result<Option<Sight>, SharedString>;

#[derive(Clone, Default)]
struct Kept {
    trial: Trial,
    known: Arc<Mutex<HashMap<u64, Proof>>>,
}

impl Global for Kept {}

#[derive(Clone)]
pub(super) struct Darkroom {
    renderer: SvgRenderer,
    kept: Kept,
    patience: Duration,
}

fn mark(svg: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    svg.hash(&mut hasher);
    hasher.finish()
}

fn drawn(
    renderer: &SvgRenderer,
    svg: &str,
    pixels: Size<DevicePixels>,
) -> Result<Arc<RenderImage>, String> {
    let read = renderer.parse_svg(svg.as_bytes());
    let drawn = read.and_then(|svg| renderer.render_parsed(&svg, SvgSize::Size(pixels)));
    drawn.map_err(|error| error.to_string())
}

pub(super) fn seen(image: &RenderImage, page: [u8; 3]) -> Sight {
    let mut sight = Sight::default();
    for pixel in image.as_bytes(0).unwrap_or_default().as_chunks::<4>().0 {
        sight.all += 1;
        let cover = u32::from(pixel[3]);
        if pixel[3] <= FAINT {
            continue;
        }
        sight.painted += 1;
        let stands_out = (0..3).any(|part| {
            let (own, under) = (u32::from(pixel[2 - part]), u32::from(page[part]));
            let shown = (own * cover + under * (255 - cover)) / 255;
            shown.abs_diff(under) > APART
        });
        sight.seen += usize::from(stands_out);
    }
    sight
}

pub(crate) fn judge(
    cx: &mut App,
) -> impl Fn(&Picture) -> Result<Sight, Refusal> + Send + Sync + use<> {
    let room = Darkroom::of(cx);
    move |picture| {
        let judged = room.judge(picture);
        judged.map_err(|why| Refusal {
            passes: why == HELD,
            why,
        })
    }
}

impl Darkroom {
    pub(super) fn of(cx: &mut App) -> Self {
        Self {
            renderer: cx.svg_renderer(),
            kept: cx.default_global::<Kept>().clone(),
            patience: PATIENCE,
        }
    }

    #[cfg(test)]
    pub(super) fn waiting(mut self, patience: Duration) -> Self {
        self.patience = patience;
        self
    }

    fn recalled(&self, mark: u64) -> Option<Proof> {
        let known = self.kept.known.lock();
        known
            .unwrap_or_else(PoisonError::into_inner)
            .get(&mark)
            .cloned()
    }

    pub(super) fn known(&self, sheet: &Sheet) -> Option<Result<(), SharedString>> {
        let Body::Picture(picture) = &sheet.drawing.body else {
            return Some(Ok(()));
        };
        let proof = self.recalled(mark(&picture.svg))?;
        Some(proof.map(|_| ()))
    }

    fn settles<T>(
        &self,
        mark: u64,
        tried: Result<Result<T, String>, Slow>,
        sight: impl Fn(&T) -> Option<Sight>,
    ) -> Result<T, SharedString> {
        let (proof, found) = match tried {
            Ok(Ok(made)) => (Some(Ok(sight(&made))), Ok(made)),
            Ok(Err(why)) => {
                let why = SharedString::from(why);
                (Some(Err(why.clone())), Err(why))
            }
            Err(slow) => {
                let why = SharedString::from(match slow {
                    Slow::TookTooLong => format!(
                        "the picture took longer than {} seconds to draw",
                        self.patience.as_secs()
                    ),
                    Slow::Held => HELD.to_owned(),
                    Slow::Fell => "the renderer gave up on this picture".to_owned(),
                });
                ((slow != Slow::Held).then(|| Err(why.clone())), Err(why))
            }
        };
        if let Err(why) = &found {
            tracing::warn!(%why, "a picture could not be drawn");
        }
        if let Some(proof) = proof {
            let known = self.kept.known.lock();
            let mut known = known.unwrap_or_else(PoisonError::into_inner);
            if known.len() >= REMEMBERED {
                known.clear();
            }
            known.insert(mark, proof);
        }
        found
    }

    pub(super) fn judge(&self, picture: &Picture) -> Result<Sight, String> {
        let mark = mark(&picture.svg);
        match self.recalled(mark) {
            Some(Ok(Some(sight))) => return Ok(sight),
            Some(Err(why)) => return Err(why.to_string()),
            Some(Ok(None)) | None => {}
        }
        let (renderer, own) = (self.renderer.clone(), picture.clone());
        let tried = self.kept.trial.of(self.patience, move || {
            let shown = (ROOMS.end / own.width.max(1.0)).min(1.0) * DENSEST;
            let image = drawn(&renderer, &own.svg, pixels(&own, sharp(&own, shown)))?;
            Ok(seen(&image, look::page_of_the_usual()))
        });
        let found = self.settles(mark, tried, |sight| Some(*sight));
        found.map_err(|why| why.to_string())
    }

    pub(super) fn develop(
        &self,
        look: &Look,
        picture: Picture,
        pixels: Size<DevicePixels>,
    ) -> Result<Painted, SharedString> {
        let mark = mark(&picture.svg);
        let is_proven = match self.recalled(mark) {
            Some(Err(why)) => return Err(why),
            Some(Ok(_)) => true,
            None => false,
        };
        let (renderer, look) = (self.renderer.clone(), look.clone());
        let work = move || {
            if !is_proven {
                picture::kept(&picture.svg).map_err(|why| why.to_string())?;
            }
            let Placed { picture, ground } = look::place(&look, picture);
            let image = drawn(&renderer, &picture.svg, pixels)?;
            Ok(Painted::new(image, ground))
        };
        if is_proven {
            return work().map_err(SharedString::from);
        }
        let tried = self.kept.trial.of(self.patience, work);
        self.settles(mark, tried, |_| None)
    }
}

#[cfg(test)]
mod tests;
