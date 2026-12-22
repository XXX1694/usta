use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ade_board::playback;
use gpui_kit::RenderImage;
use image::imageops::{self, FilterType};
use image::{Frame, RgbaImage};

const TALLEST: u32 = 900;
const LARGEST_FILE: u64 = 64 * 1024 * 1024;

#[derive(Clone)]
pub struct Still {
    pub image: Arc<RenderImage>,
    pub size: (u32, u32),
}

pub struct Reel {
    pub image: Arc<RenderImage>,
    pub times: Vec<Duration>,
}

fn turned(mut picture: RgbaImage) -> RgbaImage {
    for pixel in picture.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        pixel[3] = u8::MAX;
    }
    picture
}

pub fn still(file: &Path) -> Result<Still, String> {
    let said = |error: &dyn std::fmt::Display| error.to_string();
    let length = fs::metadata(file).map_err(|error| said(&error))?.len();
    if length > LARGEST_FILE {
        return Err("the picture is too large".to_owned());
    }
    let picture = image::open(file).map_err(|error| said(&error))?;
    let size = (picture.width(), picture.height());
    let picture = picture.into_rgba8();
    let picture = if size.1 > TALLEST {
        let width = (size.0 * TALLEST / size.1).max(1);
        imageops::resize(&picture, width, TALLEST, FilterType::Triangle)
    } else {
        picture
    };
    let image = Arc::new(RenderImage::new(vec![Frame::new(turned(picture))]));
    Ok(Still { image, size })
}

pub fn reel(file: &Path) -> Result<Reel, String> {
    let read = playback(file).map_err(|error| error.to_string())?;
    let mut times = Vec::with_capacity(read.len());
    let mut frames = Vec::with_capacity(read.len());
    for still in read {
        let (width, height) = still.size;
        let Some(picture) = RgbaImage::from_raw(width, height, still.bgra) else {
            continue;
        };
        times.push(still.at);
        frames.push(Frame::new(picture));
    }
    if frames.is_empty() {
        return Err("the film has no pictures".to_owned());
    }
    Ok(Reel {
        image: Arc::new(RenderImage::new(frames)),
        times,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_still_is_made_small_and_keeps_the_size_it_was_taken_in() -> Result<(), String> {
        let folder = tempfile::tempdir().map_err(|error| error.to_string())?;
        let file = folder.path().join("lane-1.png");
        let picture = RgbaImage::from_pixel(600, 1800, image::Rgba([250, 10, 20, 255]));
        picture.save(&file).map_err(|error| error.to_string())?;
        let still = still(&file)?;
        assert_eq!(still.size, (600, 1800));
        let size = still.image.size(0);
        assert_eq!((size.width.0, size.height.0), (300, 900));
        let bytes = still.image.as_bytes(0).ok_or("no pixels")?;
        assert_eq!(bytes[..4], [20, 10, 250, 255]);
        assert!(super::still(&folder.path().join("nothing.png")).is_err());
        assert!(reel(&file).is_err(), "a still is no film");
        Ok(())
    }
}
