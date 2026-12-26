use image::imageops::FilterType;
use image::{Rgb, RgbImage};

use super::picture::{Picture, Pixels, Turn};
use crate::frame::FrameFormat;

const DOTS: usize = 2;

impl Picture {
    pub fn small(&self, longest: u32) -> Option<RgbImage> {
        let picture = match &self.pixels {
            #[cfg(target_os = "macos")]
            Pixels::Bgra(surface) => with_bytes_of(surface, self.size, |bytes, stride| {
                shrunk(bytes, stride, self.size, longest, [2, 1, 0])
            })?,
            Pixels::Rgba { memory, stride } => {
                shrunk(memory.bytes(), *stride, self.size, longest, [0, 1, 2])?
            }
            Pixels::Encoded(frame) => {
                let format = match frame.format {
                    FrameFormat::Jpeg => image::ImageFormat::Jpeg,
                    FrameFormat::Png => image::ImageFormat::Png,
                };
                let whole = image::load_from_memory_with_format(&frame.bytes, format).ok()?;
                whole
                    .resize(longest, longest, FilterType::Triangle)
                    .into_rgb8()
            }
        };
        Some(match self.turn {
            Turn::Upright => picture,
            Turn::Quarter => image::imageops::rotate90(&picture),
            Turn::Half => image::imageops::rotate180(&picture),
            Turn::ThreeQuarters => image::imageops::rotate270(&picture),
        })
    }
}

#[cfg(target_os = "macos")]
pub(super) fn with_bytes_of<T>(
    surface: &super::Surface,
    size: (u32, u32),
    read: impl FnOnce(&[u8], usize) -> Option<T>,
) -> Option<T> {
    use objc2_io_surface::IOSurfaceLockOptions;

    let surface = &surface.0;
    let reading = IOSurfaceLockOptions::ReadOnly;
    if unsafe { surface.lock(reading, std::ptr::null_mut()) } != 0 {
        return None;
    }
    let stride = surface.bytes_per_row();
    let start = surface.base_address().cast::<u8>();
    let length = stride * size.1 as usize;
    let bytes = unsafe { std::slice::from_raw_parts(start.as_ptr(), length) };
    let seen = read(bytes, stride);
    unsafe { surface.unlock(reading, std::ptr::null_mut()) };
    seen
}

fn shrunk(
    bytes: &[u8],
    stride: usize,
    (width, height): (u32, u32),
    longest: u32,
    order: [usize; 3],
) -> Option<RgbImage> {
    let scale = (width.max(height) as f32 / longest.max(1) as f32).max(1.0);
    let side = |side: u32| ((side as f32 / scale) as u32).max(1);
    let (across, down) = (side(width), side(height));
    if bytes.len() < stride * height as usize || stride < width as usize * 4 {
        return None;
    }
    let step = scale / DOTS as f32;
    let spot = |at: u32, dot: usize, whole: u32| {
        let spot = (at as f32 * scale + (dot as f32 + 0.5) * step) as usize;
        spot.min(whole as usize - 1)
    };
    Some(RgbImage::from_fn(across, down, |x, y| {
        let mut sums = [0_u32; 3];
        for row in 0..DOTS {
            for column in 0..DOTS {
                let at = spot(y, row, height) * stride + spot(x, column, width) * 4;
                for (sum, channel) in sums.iter_mut().zip(order) {
                    *sum += u32::from(bytes[at + channel]);
                }
            }
        }
        let dots = (DOTS * DOTS) as u32;
        Rgb(sums.map(|sum| (sum / dots) as u8))
    }))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::live::Memory;

    #[test]
    fn a_small_copy_keeps_the_colours_the_shape_and_stands_upright() -> std::io::Result<()> {
        let (width, height, stride) = (80_usize, 160_usize, 352_usize);
        let mut bytes = vec![0_u8; stride * height];
        for y in 0..height {
            for x in 0..width {
                let colour = if y < height / 2 {
                    [200, 10, 20]
                } else {
                    [10, 90, 220]
                };
                bytes[y * stride + x * 4..][..3].copy_from_slice(&colour);
            }
        }
        let memory = Arc::new(Memory::holding(&bytes)?);
        let picture = Picture::rgba(memory, (80, 160), stride);
        let picture = picture.map_err(std::io::Error::other)?;
        let small = picture.small(40).ok_or(std::io::ErrorKind::InvalidData)?;
        assert_eq!(small.dimensions(), (20, 40));
        assert_eq!(small.get_pixel(10, 5).0, [200, 10, 20]);
        assert_eq!(small.get_pixel(10, 35).0, [10, 90, 220]);
        let lying = picture.turned(Turn::Quarter).small(40);
        let lying = lying.ok_or(std::io::ErrorKind::InvalidData)?;
        assert_eq!(lying.dimensions(), (40, 20));
        assert_eq!(lying.get_pixel(35, 10).0, [200, 10, 20]);
        Ok(())
    }
}
