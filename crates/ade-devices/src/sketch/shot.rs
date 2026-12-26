use image::{Rgb, RgbImage};

use super::Sketch;
use crate::live::{Area, Cut, Picture};

const AIR: f32 = 0.02;
const LEAST: f32 = 0.12;
const COVER: Rgb<u8> = Rgb([128, 128, 128]);

fn with_air(area: Area, (width, height): (u32, u32)) -> Area {
    let short = width.min(height) as f32;
    let grown = |from: f32, length: f32, side: u32| {
        let side = side as f32;
        let wanted = (length + 2.0 * AIR * short / side).max(LEAST * short / side);
        let from = from + (length - wanted) / 2.0;
        (from, wanted)
    };
    let (left, across) = grown(area.left, area.width, width);
    let (top, down) = grown(area.top, area.height, height);
    Area {
        left,
        top,
        width: across,
        height: down,
    }
}

impl Sketch {
    pub fn frame_of(&self, at: usize, shown: (u32, u32)) -> Option<Area> {
        Some(with_air(self.parts.get(at)?.area, shown))
    }

    pub fn shot(&self, picture: &Picture, at: usize) -> Option<RgbImage> {
        let shown = picture.shown_size();
        let cut = Cut::of(self.frame_of(at, shown)?, shown)?;
        let mut shot = picture.cut(cut)?;
        self.cover_what_is_private(&mut shot, cut, shown);
        Some(shot)
    }

    pub fn cover_what_is_private(&self, shot: &mut RgbImage, cut: Cut, shown: (u32, u32)) {
        let private = self.parts.iter().filter(|part| part.is_private);
        for hidden in private.filter_map(|part| Cut::of(part.area, shown)) {
            let Some(shared) = cut.shared_with(hidden) else {
                continue;
            };
            for y in shared.top..shared.bottom {
                for x in shared.left..shared.right {
                    let at = (x - cut.left, y - cut.top);
                    if let Some(pixel) = shot.get_pixel_mut_checked(at.0, at.1) {
                        *pixel = COVER;
                    }
                }
            }
        }
    }
}
