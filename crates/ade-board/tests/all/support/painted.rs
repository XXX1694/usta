use ade_devices::live::Area;
use image::{Rgb, RgbImage};

use super::Traits;

const BUTTON: Area = Area {
    left: 0.1,
    top: 0.5,
    width: 0.8,
    height: 0.1,
};

pub fn screen(traits: &Traits, taken: usize) -> RgbImage {
    let clock = traits.ticks && taken.is_multiple_of(2);
    let button = traits.paints.unwrap_or([9, 90, 200]);
    let ground = match traits.restless && taken.is_multiple_of(2) {
        true => [120, 160, 60],
        false => [250, 250, 250],
    };
    RgbImage::from_fn(200 + traits.wide, 400, |x, y| {
        Rgb(match (x, y) {
            (10..60, 4..16) if clock => [20, 20, 20],
            (20..180, 200..240) => button,
            _ => ground,
        })
    })
}

pub fn hidden(traits: &Traits) -> Vec<Area> {
    let is_hidden = traits.hides_the_button;
    is_hidden.then_some(BUTTON).into_iter().collect()
}
