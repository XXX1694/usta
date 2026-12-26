use image::imageops::{self, FilterType};
use image::{Rgb, RgbImage};

use super::Rect;

const LONGEST: u32 = 1568;
const BETWEEN: u32 = 24;
const GROUND: Rgb<u8> = Rgb([24, 24, 26]);
const FRAME: Rgb<u8> = Rgb([45, 220, 200]);
const AROUND: Rgb<u8> = Rgb([10, 10, 10]);
const THICK: u32 = 3;
const GAP: u32 = 4;

fn framed(picture: &mut RgbImage, rect: Rect) {
    let size = picture.dimensions();
    let outer = rect.grown(GAP + THICK + 1, size);
    let inner = rect.grown(GAP, size);
    let middle = rect.grown(GAP + THICK, size);
    let is_in = |rect: Rect, x: u32, y: u32| {
        (rect.left..rect.right).contains(&x) && (rect.top..rect.bottom).contains(&y)
    };
    for y in outer.top..outer.bottom {
        for x in outer.left..outer.right {
            if is_in(inner, x, y) {
                continue;
            }
            let ink = if is_in(middle, x, y) { FRAME } else { AROUND };
            picture.put_pixel(x, y, ink);
        }
    }
}

fn scaled(picture: &RgbImage, share: f32) -> RgbImage {
    let side = |side: u32| ((side as f32 * share).round() as u32).max(1);
    if share >= 1.0 {
        return picture.clone();
    }
    imageops::resize(
        picture,
        side(picture.width()),
        side(picture.height()),
        FilterType::Triangle,
    )
}

pub fn side_by_side(before: Option<&RgbImage>, after: &RgbImage, places: &[Rect]) -> RgbImage {
    let (width, height) = after.dimensions();
    let before = before.filter(|before| before.dimensions() == (width, height));
    let across = match before {
        Some(_) => width * 2 + BETWEEN,
        None => width,
    };
    let share = (LONGEST as f32 / across.max(height) as f32).min(1.0);
    let at = |side: u32| (side as f32 * share).round() as u32;
    let places: Vec<Rect> = places
        .iter()
        .map(|it| Rect {
            left: at(it.left),
            top: at(it.top),
            right: at(it.right),
            bottom: at(it.bottom),
        })
        .collect();
    let drawn = |picture: &RgbImage| {
        let mut picture = scaled(picture, share);
        for place in &places {
            framed(&mut picture, *place);
        }
        picture
    };
    let after = drawn(after);
    let Some(before) = before.map(drawn) else {
        return after;
    };
    let (width, height) = after.dimensions();
    let mut both = RgbImage::from_pixel(width * 2 + at(BETWEEN), height, GROUND);
    imageops::replace(&mut both, &before, 0, 0);
    imageops::replace(&mut both, &after, i64::from(width + at(BETWEEN)), 0);
    both
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_pictures_stand_side_by_side_with_their_places_framed() {
        let before = RgbImage::from_pixel(1206, 2622, Rgb([250, 250, 250]));
        let after = RgbImage::from_pixel(1206, 2622, Rgb([200, 30, 30]));
        let place = Rect {
            left: 300,
            top: 600,
            right: 900,
            bottom: 800,
        };
        let both = side_by_side(Some(&before), &after, &[place]);
        let (width, height) = both.dimensions();
        assert!(width.max(height) <= LONGEST + 1 && width > height / 2);
        assert_eq!(both.get_pixel(4, 4).0, [250, 250, 250]);
        assert_eq!(both.get_pixel(width - 4, 4).0, [200, 30, 30]);
        let framed = both.pixels().filter(|pixel| **pixel == FRAME).count();
        assert!(framed > 1000, "{framed}");
        let alone = side_by_side(None, &after, &[]);
        assert!(alone.pixels().all(|pixel| pixel.0 == [200, 30, 30]));
    }
}
