use image::RgbImage;

use super::Rect;
use super::changed::{TONE, is_enough};

const FAR: f32 = 1.5;
const COARSE: f32 = 0.5;
const FINE: f32 = 0.25;
const SAMPLES: u32 = 12_000;
const EXPLAINED: f32 = 0.5;
const SOFT: f32 = 80.0;
const FULL: f32 = 0.75;

pub(super) type Shift = (f32, f32);

fn at(picture: &RgbImage, x: i64, y: i64) -> [u8; 3] {
    let inside = |at: i64, side: u32| at.clamp(0, i64::from(side) - 1) as u32;
    picture
        .get_pixel(inside(x, picture.width()), inside(y, picture.height()))
        .0
}

fn blended(picture: &RgbImage, (x, y): (u32, u32), (across, down): Shift) -> [f32; 3] {
    let (x, y) = (x as f32 - across, y as f32 - down);
    let (left, top) = (x.floor(), y.floor());
    let (far, low) = (x - left, y - top);
    let (left, top) = (left as i64, top as i64);
    let corners = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| at(picture, left + dx, top + dy));
    [0, 1, 2].map(|part| {
        let [one, two, three, four] = corners.map(|corner| f32::from(corner[part]));
        let above = one + (two - one) * far;
        let below = three + (four - three) * far;
        above + (below - above) * low
    })
}

fn apart(before: &RgbImage, after: &RgbImage, place: (u32, u32), shift: Shift) -> f32 {
    let moved = blended(before, place, shift);
    let now = after.get_pixel(place.0, place.1).0;
    let parts = moved.iter().zip(now);
    parts.fold(0.0, |most, (one, other)| {
        most.max((one - f32::from(other)).abs())
    })
}

fn sum(before: &RgbImage, after: &RgbImage, rect: Rect, shift: Shift) -> f32 {
    let area = rect.width() * rect.height();
    let stride = (area / SAMPLES).max(1) as usize | 1;
    let places = (0..area).step_by(stride);
    let place = |at: u32| (rect.left + at % rect.width(), rect.top + at / rect.width());
    places
        .map(|at| apart(before, after, place(at), shift))
        .sum()
}

fn around((across, down): Shift, reach: f32, step: f32) -> impl Iterator<Item = Shift> {
    let count = (reach / step).round() as i32;
    let steps = move || (-count..=count).map(move |at| at as f32 * step);
    steps().flat_map(move |dy| steps().map(move |dx| (across + dx, down + dy)))
}

pub(super) fn moved_by(before: &RgbImage, after: &RgbImage, rect: Rect) -> Option<Shift> {
    let nearest = |shifts: &mut dyn Iterator<Item = Shift>| {
        let told = shifts.map(|shift| (sum(before, after, rect, shift), shift));
        told.min_by(|one, other| one.0.total_cmp(&other.0))
    };
    let (_, rough) = nearest(&mut around((0.0, 0.0), FAR, COARSE))?;
    let (left, shift) = nearest(&mut around(rough, FINE, FINE))?;
    let whole = sum(before, after, rect, (0.0, 0.0));
    (left < whole * EXPLAINED).then_some(shift)
}

pub(super) fn is_another_still(
    before: &RgbImage,
    after: &RgbImage,
    rect: Rect,
    shift: Shift,
) -> bool {
    let places = (rect.top..rect.bottom).flat_map(|y| (rect.left..rect.right).map(move |x| (x, y)));
    let far = places.map(|place| apart(before, after, place, shift));
    let far: Vec<f32> = far.collect();
    let count = |least: f32| far.iter().filter(|it| **it > least).count();
    let is_full = count(f32::from(TONE)) as f32 >= far.len() as f32 * FULL;
    is_full || is_enough(count(SOFT), rect)
}

#[cfg(test)]
mod tests {
    use image::Rgb;

    use super::super::changed;
    use super::*;

    const SIZE: (u32, u32) = (320, 240);
    const FINER: u32 = 8;
    const BLACK: [u8; 3] = [20, 20, 24];
    const GLYPHS: [[&str; 7]; 4] = [
        [
            "####.", "#...#", "#...#", "####.", "#....", "#....", "#....",
        ],
        [
            ".###.", "....#", ".####", "#...#", "#...#", ".####", ".....",
        ],
        [
            "#...#", "#...#", "#...#", ".####", "....#", "....#", ".###.",
        ],
        [
            "#####", "....#", "...#.", "..#..", ".#...", "#....", "#....",
        ],
    ];

    struct Word {
        glyphs: &'static [usize],
        stem: f32,
        down: f32,
        ink: [u8; 3],
    }

    const PAY: Word = Word {
        glyphs: &[0, 1, 2],
        stem: 5.0,
        down: 0.0,
        ink: BLACK,
    };

    fn is_inked(word: &Word, x: f32, y: f32) -> bool {
        let (x, y) = ((x - 40.0) / word.stem, (y - 60.0 - word.down) / word.stem);
        if x < 0.0 || y < 0.0 {
            return false;
        }
        let (column, row) = (x as usize, y as usize);
        let glyph = word.glyphs.get(column / 6).map(|glyph| GLYPHS[*glyph]);
        let line = glyph.and_then(|glyph| glyph.get(row).copied());
        line.and_then(|line| line.as_bytes().get(column % 6)) == Some(&b'#')
    }

    fn shown(word: &Word) -> RgbImage {
        RgbImage::from_fn(SIZE.0, SIZE.1, |x, y| {
            let parts = (0..FINER * FINER).map(|at| (at % FINER, at / FINER));
            let share = |at: u32, part: u32| at as f32 + (part as f32 + 0.5) / FINER as f32;
            let inked = parts.filter(|(dx, dy)| is_inked(word, share(x, *dx), share(y, *dy)));
            let ink = inked.count() as f32 / (FINER * FINER) as f32;
            Rgb(word
                .ink
                .map(|part| (255.0 - (255.0 - f32::from(part)) * ink) as u8))
        })
    }

    #[test]
    fn a_word_drawn_a_little_lower_is_the_same_word() {
        for stem in [2.0, 3.0, 5.0] {
            let first = shown(&Word { stem, ..PAY });
            for down in [0.3, 0.5, 0.8, 1.0, 1.4] {
                let later = shown(&Word { stem, down, ..PAY });
                let places = changed(&first, &later, &[]);
                assert!(places.is_empty(), "{stem}, {down}: {places:?}");
            }
        }
    }

    #[test]
    fn another_letter_another_colour_and_a_real_step_are_found() {
        for (stem, down) in [(2.0, 0.0), (2.0, 0.6), (5.0, 0.0), (5.0, 1.0)] {
            let first = shown(&Word { stem, ..PAY });
            let word = Word { stem, down, ..PAY };
            let others = [
                Word {
                    glyphs: &[0, 1, 3],
                    ..word
                },
                Word {
                    ink: [32, 92, 226],
                    ..word
                },
                Word { down: 6.0, ..word },
            ];
            let ground = [235_u32, 240, 250];
            let mut on_another = shown(&word);
            for pixel in on_another.pixels_mut() {
                let lit = pixel.0.iter().zip(ground);
                let lit: Vec<u8> = lit
                    .map(|(ink, ground)| (u32::from(*ink) * ground / 255) as u8)
                    .collect();
                pixel.0.copy_from_slice(&lit);
            }
            let places = changed(&first, &on_another, &[]);
            assert!(!places.is_empty(), "{stem}, {down}: the ground");
            for (at, other) in others.iter().enumerate() {
                let places = changed(&first, &shown(other), &[]);
                assert!(!places.is_empty(), "{stem}, {down}: {at}");
            }
        }
    }
}
