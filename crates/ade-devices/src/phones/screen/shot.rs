use std::io;
use std::sync::Arc;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder as _};

use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::{Memory, Picture, Pixels};

const BYTES: usize = 4;
const LONGEST_SIDE: u32 = 8192;
const ROOM_AT_THE_END: usize = 256;

#[derive(Debug)]
pub(super) struct Shot {
    memory: Arc<Memory>,
    size: (u32, u32),
    stride: usize,
}

pub(super) fn is_a_screen((width, height): (u32, u32), stride: usize) -> bool {
    let is_a_side = |side: u32| (1..=LONGEST_SIDE).contains(&side);
    let row = width as usize * BYTES;
    is_a_side(width) && is_a_side(height) && (row..row + ROOM_AT_THE_END).contains(&stride)
}

impl Shot {
    pub(super) fn holding(memory: Memory, size: (u32, u32), stride: usize) -> Self {
        Self {
            memory: Arc::new(memory),
            size,
            stride,
        }
    }

    pub(super) fn of_bgra(rows: &[u8], from: usize, size: (u32, u32)) -> io::Result<Self> {
        let row = size.0 as usize * BYTES;
        let height = size.1 as usize;
        let stride = row.next_multiple_of(ROOM_AT_THE_END);
        let is_whole = from >= row && rows.len() >= from * height.saturating_sub(1) + row;
        if !is_a_screen(size, stride) || !is_whole {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("no screen of {} by {}", size.0, size.1),
            ));
        }
        let mut memory = Memory::blank(stride * height)?;
        let lines = memory.bytes_mut().chunks_exact_mut(stride);
        for (to, from) in lines.zip(rows.chunks(from)) {
            let pixels = to[..row].as_chunks_mut::<BYTES>().0.iter_mut();
            for (to, [blue, green, red, _]) in pixels.zip(from[..row].as_chunks::<BYTES>().0) {
                *to = [*red, *green, *blue, u8::MAX];
            }
        }
        Ok(Self::holding(memory, size, stride))
    }

    pub(super) fn share(&self) -> Self {
        Self {
            memory: Arc::clone(&self.memory),
            ..*self
        }
    }

    pub(super) fn bytes(&self) -> &[u8] {
        self.memory.bytes()
    }

    pub(super) fn size(&self) -> (u32, u32) {
        self.size
    }

    pub(super) fn stride(&self) -> usize {
        self.stride
    }

    pub(super) fn is_like(&self, other: &Shot) -> bool {
        self.size == other.size && self.bytes() == other.bytes()
    }

    pub(super) fn picture(self) -> Result<Picture, DeviceError> {
        Picture::rgba(self.memory, self.size, self.stride)
    }
}

pub(super) fn still(picture: &Picture) -> Result<Frame, DeviceError> {
    let Pixels::Rgba { memory, stride } = &picture.pixels else {
        return Err(DeviceError::Parse("the picture has no rows".to_owned()));
    };
    let (width, height) = picture.size;
    let row = width as usize * BYTES;
    let rows = memory.bytes().chunks(*stride).take(height as usize);
    let pixels = rows.flat_map(|line| line[..row].as_chunks::<BYTES>().0);
    let colours: Vec<u8> = pixels
        .flat_map(|[red, green, blue, _]| [*red, *green, *blue])
        .collect();
    let mut png = Vec::new();
    PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Adaptive)
        .write_image(&colours, width, height, ExtendedColorType::Rgb8)
        .map_err(|error| DeviceError::Parse(error.to_string()))?;
    Ok(Frame::png(png))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_of_the_mac_become_a_picture_of_the_same_size_and_colours() -> io::Result<()> {
        let blue_then_red = [255, 0, 0, 7, 0, 0, 255, 7, 1, 1, 1, 1];
        let rows = [blue_then_red, blue_then_red].concat();
        let shot = Shot::of_bgra(&rows[..20], 12, (2, 2))?;
        assert!(shot.stride().is_multiple_of(ROOM_AT_THE_END));
        let kept = shot.share();
        let frame = shot.picture().and_then(|picture| still(&picture));
        let frame = frame.map_err(io::Error::other)?;
        let seen = image::load_from_memory(&frame.bytes).map_err(io::Error::other)?;
        let seen = seen.into_rgb8();
        assert_eq!(seen.dimensions(), (2, 2));
        assert_eq!(seen.get_pixel(0, 1).0, [0, 0, 255]);
        assert_eq!(seen.get_pixel(1, 1).0, [255, 0, 0]);
        assert!(kept.is_like(&Shot::of_bgra(&rows, 12, (2, 2))?));
        Ok(())
    }

    #[test]
    fn rows_that_are_too_few_or_too_short_are_no_screen() {
        assert!(Shot::of_bgra(&[0; 16], 8, (2, 3)).is_err());
        assert!(Shot::of_bgra(&[0; 64], 4, (2, 2)).is_err());
        assert!(Shot::of_bgra(&[], 0, (0, 0)).is_err());
    }
}
