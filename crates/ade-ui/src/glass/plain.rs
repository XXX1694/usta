use std::sync::Arc;

use ade_devices::live::{Picture, Pixels, Turn};
use anyhow::{Context as _, Result, bail};
use gpui_kit::RenderImage;
use image::imageops::{self, FilterType};
use image::{ImageFormat, RgbaImage};

pub(super) fn decoded(frame: &ade_devices::Frame) -> Result<RgbaImage> {
    let format = match frame.format {
        ade_devices::FrameFormat::Jpeg => ImageFormat::Jpeg,
        ade_devices::FrameFormat::Png => ImageFormat::Png,
    };
    Ok(image::load_from_memory_with_format(&frame.bytes, format)?.into_rgba8())
}

pub(super) fn drawn(picture: &Picture, shown: (u32, u32)) -> Result<Arc<RenderImage>> {
    let source = rows_of(picture)?;
    let upright = match picture.turn {
        Turn::Upright => source,
        Turn::Quarter => imageops::rotate90(&source),
        Turn::Half => imageops::rotate180(&source),
        Turn::ThreeQuarters => imageops::rotate270(&source),
    };
    let mut scaled = imageops::resize(&upright, shown.0, shown.1, FilterType::Triangle);
    for pixel in scaled.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        pixel[3] = u8::MAX;
    }
    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(scaled)])))
}

fn rows_of(picture: &Picture) -> Result<RgbaImage> {
    let (width, height) = picture.size;
    match &picture.pixels {
        Pixels::Encoded(frame) => decoded(frame),
        Pixels::Rgba { memory, stride } => {
            let row = width as usize * 4;
            let rows = memory
                .bytes()
                .chunks(*stride)
                .take(height as usize)
                .flat_map(|line| &line[..row])
                .copied()
                .collect();
            RgbaImage::from_raw(width, height, rows).context("the picture has too few rows")
        }
        #[cfg(target_os = "macos")]
        Pixels::Bgra(_) => bail!("a surface can only be shown with Metal"),
    }
}

#[cfg(test)]
mod tests {
    use ade_devices::live::Memory;

    use super::*;

    #[test]
    fn a_picture_is_scaled_and_turned_without_metal() -> Result<()> {
        let mut memory = Memory::blank(4 * 4 * 2)?;
        for (at, pixel) in memory
            .bytes_mut()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            *pixel = if at % 4 < 2 {
                [250, 10, 20, 255]
            } else {
                [10, 20, 250, 255]
            };
        }
        let picture = Picture::rgba(Arc::new(memory), (4, 2), 16)?.turned(Turn::Quarter);
        let image = drawn(&picture, (2, 4))?;
        let size = image.size(0);
        assert_eq!((size.width.0, size.height.0), (2, 4));
        let bytes = image.as_bytes(0).context("no pixels")?;
        assert_eq!(bytes[..4], [20, 10, 250, 255], "red is on top now");
        assert_eq!(bytes[bytes.len() - 4..], [250, 20, 10, 255]);
        Ok(())
    }
}
