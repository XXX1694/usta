use std::fs;
use std::io::Cursor;
use std::path::Path;

use ade_devices::Frame;
use ade_devices::live::{Area, Cut};
use image::{ImageFormat, Rgb, RgbImage};

use crate::looks::Rect;
use crate::scenario::Platform;

const COVER: Rgb<u8> = Rgb([128, 128, 128]);
const TALL: f32 = 1.9;
const BAR_OF_A_TALL_IPHONE: f32 = 0.072;
const BAR_OF_AN_APPLE: f32 = 0.032;
const BAR_OF_AN_ANDROID: f32 = 0.055;

pub(super) fn pictured(frame: &Frame) -> Result<RgbImage, String> {
    let picture = image::load_from_memory(&frame.bytes);
    Ok(picture.map_err(|error| error.to_string())?.into_rgb8())
}

pub(super) fn covered(picture: &mut RgbImage, area: Area) -> Option<Rect> {
    let rect = Rect::from(Cut::of(area, picture.dimensions())?);
    for y in rect.top..rect.bottom {
        for x in rect.left..rect.right {
            picture.put_pixel(x, y, COVER);
        }
    }
    Some(rect)
}

pub(super) fn bar_of(platform: Platform, (width, height): (u32, u32)) -> Option<Rect> {
    let is_upright = height > width;
    let is_tall = height as f32 > width as f32 * TALL;
    let share = match platform {
        Platform::Web => return None,
        Platform::Ios if is_tall => BAR_OF_A_TALL_IPHONE,
        Platform::Ios if is_upright => BAR_OF_AN_APPLE,
        Platform::Ios => return None,
        Platform::Android => BAR_OF_AN_ANDROID,
    };
    Some(Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: (height as f32 * share).ceil() as u32,
    })
}

pub(super) fn kept(picture: &RgbImage, file: &Path) -> Result<(), String> {
    let said = |error: std::io::Error| error.to_string();
    let mut bytes = Cursor::new(Vec::new());
    let written = picture.write_to(&mut bytes, ImageFormat::Png);
    written.map_err(|error| error.to_string())?;
    let folder = file.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder).map_err(said)?;
    fs::write(file, bytes.into_inner()).map_err(said)
}
