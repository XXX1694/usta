use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::thread;

use ade_devices::Frame;
use ade_devices::live::{Area, Cut};
use image::{ImageFormat, Rgb, RgbImage};

use super::{Player, STOPPED};
use crate::looks::screens::CAME_OR_WENT;
use crate::looks::{Look, Rect, calm};
use crate::scenario::Platform;

const COVER: Rgb<u8> = Rgb([128, 128, 128]);
const TALL: f32 = 1.9;
const BAR_OF_A_TALL_IPHONE: f32 = 0.072;
const BAR_OF_AN_APPLE: f32 = 0.032;
const BAR_OF_AN_ANDROID: f32 = 0.055;

fn pictured(frame: &Frame) -> Result<RgbImage, String> {
    let picture = image::load_from_memory(&frame.bytes);
    Ok(picture.map_err(|error| error.to_string())?.into_rgb8())
}

fn covered(picture: &mut RgbImage, area: Area) -> Option<Rect> {
    let rect = Rect::from(Cut::of(area, picture.dimensions())?);
    for y in rect.top..rect.bottom {
        for x in rect.left..rect.right {
            picture.put_pixel(x, y, COVER);
        }
    }
    Some(rect)
}

fn bar_of(platform: Platform, (width, height): (u32, u32)) -> Option<Rect> {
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

fn kept(picture: &RgbImage, file: &Path) -> Result<(), String> {
    let said = |error: std::io::Error| error.to_string();
    let mut bytes = Cursor::new(Vec::new());
    let written = picture.write_to(&mut bytes, ImageFormat::Png);
    written.map_err(|error| error.to_string())?;
    let folder = file.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder).map_err(said)?;
    fs::write(file, bytes.into_inner()).map_err(said)
}

impl Player<'_> {
    pub(crate) fn looks(&mut self, file: &Path) -> Result<Look, String> {
        let covers = self.seat.covers()?;
        let pause = self.script.patience.pause * 2;
        let (seat, stop) = (&mut *self.seat, self.stop);
        let take = || pictured(&seat.still()?);
        let waits = || {
            thread::sleep(pause);
            match stop.is_wanted() {
                true => Err(STOPPED.to_owned()),
                false => Ok(()),
            }
        };
        let (mut picture, mut moves) = calm(take, waits)?;
        if self.seat.covers()?.private != covers.private {
            return Err(CAME_OR_WENT.to_owned());
        }
        let size = picture.dimensions();
        let not_the_app = covers.not_the_app.into_iter();
        moves.extend(not_the_app.filter_map(|area| Cut::of(area, size).map(Rect::from)));
        for area in covers.private {
            moves.extend(covered(&mut picture, area));
        }
        moves.extend(bar_of(self.script.platform, size));
        kept(&picture, file)?;
        Ok(Look {
            file: file.to_path_buf(),
            size,
            mood: self.seat.mood(),
            moves,
        })
    }
}
