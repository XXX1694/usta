use std::fs;
use std::path::Path;
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::Frame;
use image::imageops::{self, FilterType};

const LONGEST: u32 = 2000;
const LARGEST_FILE: u64 = 64 * 1024 * 1024;

pub(super) fn print(file: &Path) -> Option<Arc<RenderImage>> {
    let is_fit = fs::metadata(file).is_ok_and(|about| about.len() <= LARGEST_FILE);
    let picture = is_fit.then(|| image::open(file))?.ok()?.into_rgba8();
    let longest = picture.width().max(picture.height());
    let mut picture = match longest > LONGEST {
        true => {
            let side = |side: u32| (side * LONGEST / longest).max(1);
            let (width, height) = (side(picture.width()), side(picture.height()));
            imageops::resize(&picture, width, height, FilterType::Triangle)
        }
        false => picture,
    };
    for pixel in picture.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        pixel[3] = u8::MAX;
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(picture)])))
}
