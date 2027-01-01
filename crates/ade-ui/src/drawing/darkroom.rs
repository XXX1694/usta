use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ade_draw::picture::{self, Judged, Refusal, Seen, Sight};
use ade_draw::{Body, Picture};
use gpui_kit::{App, DevicePixels, Global, RenderImage, SharedString, Size, SvgRenderer, SvgSize};

use super::laid::Sheet;
use super::measure::{changed, seen};
use super::raster::{Painted, area, pixels, sharp, within};
use super::trial::{Slow, Trial};
use crate::look::{self, Look, Placed};
use crate::tokens::drawing::{PATIENCE, ROOMS};

const DENSEST: f32 = 2.0;
const REMEMBERED: usize = 512;
const HELD: &str =
    "another picture that takes too long is still being drawn, so this one was not tried";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Undrawn {
    Refused(SharedString),
    Waits,
}

#[derive(Clone, Copy)]
struct Proven {
    sight: Option<Sight>,
    drawn: u64,
    too_many: u64,
}

type Proof = Result<Proven, SharedString>;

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

#[derive(Clone)]
struct Job {
    renderer: SvgRenderer,
    look: Look,
    picture: Picture,
}

impl Job {
    fn at(&self, size: Size<DevicePixels>) -> Result<Painted, String> {
        let Placed { picture, ground } = look::place(&self.look, self.picture.clone());
        let image = drawn(&self.renderer, &picture.svg, size)?;
        Ok(Painted::new(image, ground))
    }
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

fn at_the_trial(picture: &Picture) -> Size<DevicePixels> {
    let shown = (ROOMS.end / picture.width.max(1.0)).min(1.0) * DENSEST;
    pixels(picture, sharp(picture, shown))
}

fn refused(why: String) -> Undrawn {
    Undrawn::Refused(why.into())
}

pub(crate) fn judge(
    cx: &mut App,
) -> impl Fn(&Picture) -> Result<Judged, Refusal> + Send + Sync + use<> {
    let room = Darkroom::of(cx);
    move |picture| {
        let judged = room.settle(picture);
        judged.map_err(|undrawn| match undrawn {
            Undrawn::Refused(why) => Refusal {
                why: why.to_string(),
                passes: false,
            },
            Undrawn::Waits => Refusal {
                why: HELD.to_owned(),
                passes: true,
            },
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

    #[cfg(test)]
    pub(super) fn trial(&self) -> &Trial {
        &self.kept.trial
    }

    pub(super) fn free(&self) -> impl Future<Output = ()> + use<> {
        self.kept.trial.free()
    }

    fn recalled(&self, mark: u64) -> Option<Proof> {
        let known = self.kept.known.lock();
        known
            .unwrap_or_else(PoisonError::into_inner)
            .get(&mark)
            .cloned()
    }

    fn learns(&self, mark: u64, learn: impl FnOnce(Option<Proven>) -> Proof) {
        let known = self.kept.known.lock();
        let mut known = known.unwrap_or_else(PoisonError::into_inner);
        if known.len() >= REMEMBERED && !known.contains_key(&mark) {
            known.clear();
        }
        let before = known.get(&mark).and_then(|proof| proof.clone().ok());
        known.insert(mark, learn(before));
    }

    fn proves(&self, mark: u64, pixels: u64, sight: Option<Sight>) {
        self.learns(mark, |before| {
            Ok(Proven {
                sight: sight.or(before.and_then(|it| it.sight)),
                drawn: pixels.max(before.map_or(0, |it| it.drawn)),
                too_many: before.map_or(u64::MAX, |it| it.too_many),
            })
        });
    }

    fn refuses(&self, mark: u64, why: String) -> Undrawn {
        tracing::warn!(%why, "a picture could not be drawn");
        let why = SharedString::from(why);
        self.learns(mark, |_| Err(why.clone()));
        Undrawn::Refused(why)
    }

    fn says(&self, slow: Slow) -> String {
        match slow {
            Slow::TookTooLong => format!(
                "the picture took longer than {} seconds to draw",
                self.patience.as_secs()
            ),
            Slow::Held => HELD.to_owned(),
            Slow::Fell => "the renderer gave up on this picture".to_owned(),
        }
    }

    fn settles<T>(&self, mark: u64, tried: Result<Result<T, String>, Slow>) -> Result<T, Undrawn> {
        match tried {
            Ok(Ok(made)) => Ok(made),
            Ok(Err(why)) => Err(self.refuses(mark, why)),
            Err(Slow::Held) => Err(Undrawn::Waits),
            Err(slow) => Err(self.refuses(mark, self.says(slow))),
        }
    }

    fn fitted(
        &self,
        mark: u64,
        picture: &Picture,
        asked: Size<DevicePixels>,
    ) -> Result<Size<DevicePixels>, Undrawn> {
        match picture::painted_on_at_most(&picture.svg) {
            Ok(most) => Ok(within(asked, most)),
            Err(why) => Err(self.refuses(mark, why.to_string())),
        }
    }

    pub(super) fn known(&self, sheet: &Sheet) -> Option<Result<(), SharedString>> {
        let Body::Picture(picture) = &sheet.drawing.body else {
            return Some(Ok(()));
        };
        let proof = self.recalled(mark(&picture.svg))?;
        Some(proof.map(|_| ()))
    }

    pub(super) fn judge(&self, picture: &Picture) -> Result<Sight, Undrawn> {
        let mark = mark(&picture.svg);
        match self.recalled(mark) {
            Some(Ok(Proven {
                sight: Some(sight), ..
            })) => return Ok(sight),
            Some(Err(why)) => return Err(Undrawn::Refused(why)),
            Some(Ok(_)) | None => {}
        }
        let size = self.fitted(mark, picture, at_the_trial(picture))?;
        let (renderer, svg) = (self.renderer.clone(), picture.svg.clone());
        let tried = self.kept.trial.of(self.patience, move || {
            let image = drawn(&renderer, &svg, size)?;
            Ok(seen(&image, look::page_of_the_usual()))
        });
        let sight = self.settles(mark, tried)?;
        self.proves(mark, area(size), Some(sight));
        Ok(sight)
    }

    fn lit(&self, own: &Picture, sight: Sight) -> Result<Judged, Undrawn> {
        let as_written = Judged::as_written(sight);
        let Some(lit) = own.in_the_ink_of_the_page() else {
            return Ok(as_written);
        };
        let mark = mark(&lit.svg);
        let Ok(size) = self.fitted(mark, &lit, at_the_trial(&lit)) else {
            return Ok(as_written);
        };
        let (renderer, written, in_the_ink) =
            (self.renderer.clone(), own.svg.clone(), lit.svg.clone());
        let tried = self.kept.trial.of(self.patience, move || {
            let page = look::page_of_the_usual();
            let own = drawn(&renderer, &written, size)?;
            let lit = drawn(&renderer, &in_the_ink, size)?;
            Ok((seen(&lit, page), changed(&own, &lit, page)))
        });
        match self.settles(mark, tried) {
            Ok((shown, change)) => {
                self.proves(mark, area(size), Some(shown));
                let wanted = sight.wants_the_ink_of_the_page(shown, change);
                Ok(Judged {
                    sight,
                    lit: wanted.then_some(lit),
                    is_black_in_parts: !wanted && change.leaves_black_parts(sight.all),
                })
            }
            Err(Undrawn::Waits) => Err(Undrawn::Waits),
            Err(Undrawn::Refused(_)) => Ok(as_written),
        }
    }

    pub(super) fn settle(&self, picture: &Picture) -> Result<Judged, Undrawn> {
        let sight = self.judge(picture)?;
        match sight.seen() {
            Seen::Nothing => Ok(Judged::as_written(sight)),
            Seen::Hardly | Seen::Well => self.lit(picture, sight),
        }
    }

    pub(super) fn develop(
        &self,
        look: &Look,
        picture: Picture,
        asked: Size<DevicePixels>,
    ) -> Result<Painted, Undrawn> {
        let mark = mark(&picture.svg);
        let known = match self.recalled(mark) {
            Some(Err(why)) => return Err(Undrawn::Refused(why)),
            Some(Ok(known)) => Some(known),
            None => None,
        };
        let job = Job {
            renderer: self.renderer.clone(),
            look: look.clone(),
            picture,
        };
        if known.is_some_and(|known| area(asked) <= known.drawn) {
            return job.at(asked).map_err(refused);
        }
        let fitted = self.fitted(mark, &job.picture, asked)?;
        if let Some(known) = known {
            if area(fitted) <= known.drawn {
                return job.at(fitted).map_err(refused);
            }
            if area(fitted) >= known.too_many {
                return job.at(within(asked, known.drawn)).map_err(refused);
            }
        }
        let hand = job.clone();
        let tried = self.kept.trial.of(self.patience, move || hand.at(fitted));
        match (tried, known) {
            (Ok(Ok(painted)), _) => {
                self.proves(mark, area(fitted), None);
                Ok(painted)
            }
            (tried, None) => self.settles(mark, tried),
            (tried, Some(known)) => {
                if !matches!(tried, Err(Slow::Held)) {
                    self.learns(mark, |before| {
                        let before = before.unwrap_or(known);
                        Ok(Proven {
                            too_many: before.too_many.min(area(fitted)),
                            ..before
                        })
                    });
                }
                job.at(within(asked, known.drawn)).map_err(refused)
            }
        }
    }
}

#[cfg(test)]
mod tests;
