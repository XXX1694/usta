use image::RgbImage;

use super::picture::{Picture, Pixels, Turn};
use super::place::Area;
use crate::frame::FrameFormat;

const RGBA: [usize; 3] = [0, 1, 2];
#[cfg(target_os = "macos")]
const BGRA: [usize; 3] = [2, 1, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl Cut {
    pub fn of(area: Area, (width, height): (u32, u32)) -> Option<Self> {
        let edges = |from: f32, length: f32, side: u32| {
            let side = side as f32;
            let first = (from * side).floor().clamp(0.0, side) as u32;
            let last = ((from + length) * side).ceil().clamp(0.0, side) as u32;
            (last > first).then_some((first, last))
        };
        let (left, right) = edges(area.left, area.width, width)?;
        let (top, bottom) = edges(area.top, area.height, height)?;
        Some(Self {
            left,
            top,
            right,
            bottom,
        })
    }

    pub fn shared_with(self, other: Self) -> Option<Self> {
        let shared = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (shared.right > shared.left && shared.bottom > shared.top).then_some(shared)
    }

    fn native(self, turn: Turn, (width, height): (u32, u32)) -> Self {
        let Self {
            left,
            top,
            right,
            bottom,
        } = self;
        let (across, down) = match turn {
            Turn::Upright => ((left, right), (top, bottom)),
            Turn::Quarter => ((top, bottom), (height - right, height - left)),
            Turn::Half => (
                (width - right, width - left),
                (height - bottom, height - top),
            ),
            Turn::ThreeQuarters => ((width - bottom, width - top), (left, right)),
        };
        Self {
            left: across.0,
            top: down.0,
            right: across.1,
            bottom: down.1,
        }
    }

    fn size(self) -> (u32, u32) {
        (self.right - self.left, self.bottom - self.top)
    }

    fn is_within(self, (width, height): (u32, u32)) -> bool {
        self.right <= width && self.bottom <= height
    }
}

fn taken(bytes: &[u8], stride: usize, cut: Cut, order: [usize; 3]) -> Option<RgbImage> {
    let (width, height) = cut.size();
    let from = |row: u32| (cut.top + row) as usize * stride + cut.left as usize * 4;
    let end = from(height.checked_sub(1)?) + width as usize * 4;
    if end > bytes.len() || stride < cut.right as usize * 4 {
        return None;
    }
    Some(RgbImage::from_fn(width, height, |x, y| {
        let at = from(y) + x as usize * 4;
        image::Rgb(order.map(|channel| bytes[at + channel]))
    }))
}

impl Picture {
    pub fn cut(&self, cut: Cut) -> Option<RgbImage> {
        if !cut.is_within(self.shown_size()) {
            return None;
        }
        let native = cut.native(self.turn, self.size);
        let piece = match &self.pixels {
            #[cfg(target_os = "macos")]
            Pixels::Bgra(surface) => {
                super::small::with_bytes_of(surface, self.size, |all, row| {
                    taken(all, row, native, BGRA)
                })?
            }
            Pixels::Rgba { memory, stride } => taken(memory.bytes(), *stride, native, RGBA)?,
            Pixels::Encoded(frame) => {
                let format = match frame.format {
                    FrameFormat::Jpeg => image::ImageFormat::Jpeg,
                    FrameFormat::Png => image::ImageFormat::Png,
                };
                let whole = image::load_from_memory_with_format(&frame.bytes, format).ok()?;
                let (width, height) = native.size();
                whole
                    .crop_imm(native.left, native.top, width, height)
                    .into_rgb8()
            }
        };
        Some(match self.turn {
            Turn::Upright => piece,
            Turn::Quarter => image::imageops::rotate90(&piece),
            Turn::Half => image::imageops::rotate180(&piece),
            Turn::ThreeQuarters => image::imageops::rotate270(&piece),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::frame::Frame;
    use crate::live::{Memory, Place};

    const SIZE: (u32, u32) = (12, 20);
    const STRIDE: usize = 64;

    fn colour(x: u32, y: u32) -> [u8; 3] {
        [x as u8 * 10, y as u8 * 10, 7]
    }

    fn picture() -> std::io::Result<Picture> {
        let mut bytes = vec![0_u8; STRIDE * SIZE.1 as usize];
        for y in 0..SIZE.1 {
            for x in 0..SIZE.0 {
                let at = y as usize * STRIDE + x as usize * 4;
                bytes[at..at + 3].copy_from_slice(&colour(x, y));
            }
        }
        let memory = Arc::new(Memory::holding(&bytes)?);
        Picture::rgba(memory, SIZE, STRIDE).map_err(std::io::Error::other)
    }

    #[test]
    fn a_piece_is_cut_where_the_person_sees_it_however_the_device_is_held() -> std::io::Result<()> {
        for turn in [
            Turn::Upright,
            Turn::Quarter,
            Turn::Half,
            Turn::ThreeQuarters,
        ] {
            let picture = picture()?.turned(turn);
            let (width, height) = picture.shown_size();
            let cut = Cut {
                left: 2,
                top: 5,
                right: 7,
                bottom: 9,
            };
            let piece = picture.cut(cut).ok_or(std::io::ErrorKind::InvalidData)?;
            assert_eq!(piece.dimensions(), (5, 4), "{turn:?}");
            for (x, y, pixel) in piece.enumerate_pixels() {
                let shown = Place::new(
                    (cut.left + x) as f32 / width as f32 + 0.5 / width as f32,
                    (cut.top + y) as f32 / height as f32 + 0.5 / height as f32,
                );
                let native = turn.native(shown);
                let (across, down) = (native.x * SIZE.0 as f32, native.y * SIZE.1 as f32);
                assert_eq!(pixel.0, colour(across as u32, down as u32), "{turn:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn an_encoded_picture_is_cut_too_and_nothing_outside_of_it() -> std::io::Result<()> {
        let whole = RgbImage::from_fn(SIZE.0, SIZE.1, |x, y| image::Rgb(colour(x, y)));
        let mut png = std::io::Cursor::new(Vec::new());
        let written = whole.write_to(&mut png, image::ImageFormat::Png);
        written.map_err(std::io::Error::other)?;
        let frame = Arc::new(Frame::png(png.into_inner()));
        let picture = Picture::encoded(frame).map_err(std::io::Error::other)?;
        let half = Area {
            left: 0.5,
            top: 0.5,
            width: 2.0,
            height: 0.25,
        };
        let cut = Cut::of(half, SIZE).ok_or(std::io::ErrorKind::InvalidData)?;
        assert_eq!((cut.left, cut.top, cut.right, cut.bottom), (6, 10, 12, 15));
        let piece = picture.cut(cut).ok_or(std::io::ErrorKind::InvalidData)?;
        assert_eq!(piece.get_pixel(0, 0).0, colour(6, 10));
        let beyond = Cut { right: 13, ..cut };
        assert!(picture.cut(beyond).is_none());
        let away = Area { left: 1.5, ..half };
        assert_eq!(Cut::of(away, SIZE), None);
        Ok(())
    }
}
