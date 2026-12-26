use image::RgbImage;

use super::Rect;
use super::changed::{TONE, enough};

const SHIFTS: [i64; 5] = [0, -1, 1, -2, 2];
const MARGIN: u32 = 2;
const AROUND: [i64; 3] = [-1, 0, 1];

type Place = (i64, i64);

fn at(picture: &RgbImage, (x, y): Place) -> [u8; 3] {
    let inside = |at: i64, side: u32| at.clamp(0, i64::from(side) - 1) as u32;
    picture
        .get_pixel(inside(x, picture.width()), inside(y, picture.height()))
        .0
}

fn is_far(one: [u8; 3], other: [u8; 3]) -> bool {
    let mut parts = one.into_iter().zip(other);
    parts.any(|(one, other)| one.abs_diff(other) > TONE)
}

fn is_near(picture: &RgbImage, (x, y): Place, colour: [u8; 3]) -> bool {
    let (mut least, mut most) = ([u8::MAX; 3], [u8::MIN; 3]);
    for down in AROUND {
        for across in AROUND {
            let known = at(picture, (x + across, y + down));
            for part in 0..known.len() {
                least[part] = least[part].min(known[part]);
                most[part] = most[part].max(known[part]);
            }
        }
    }
    let mut parts = colour.into_iter().enumerate();
    parts.all(|(at, part)| {
        let range = least[at].saturating_sub(TONE)..=most[at].saturating_add(TONE);
        range.contains(&part)
    })
}

fn is_odd(before: &RgbImage, after: &RgbImage, (x, y): Place, (across, down): Place) -> bool {
    let (was, is) = ((x - across, y - down), (x, y));
    let (old, new) = (at(before, was), at(after, is));
    is_far(old, new) && !(is_near(before, was, new) && is_near(after, is, old))
}

pub(super) fn is_drawn_anew(before: &RgbImage, after: &RgbImage, cell: Rect) -> bool {
    let wide = cell.grown(MARGIN, after.dimensions());
    let places = (wide.top..wide.bottom).flat_map(|y| (wide.left..wide.right).map(move |x| (x, y)));
    let mut shifts = SHIFTS
        .into_iter()
        .flat_map(|down| SHIFTS.map(|across| (across, down)));
    shifts.all(|shift| {
        let places = places.clone().map(|(x, y)| (i64::from(x), i64::from(y)));
        let odd = places.filter(|place| is_odd(before, after, *place, shift));
        odd.take(enough(cell)).count() == enough(cell)
    })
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
    fn a_word_drawn_a_little_larger_or_bolder_is_the_same_word() {
        for stem in [3.0, 5.0] {
            let first = shown(&Word { stem, ..PAY });
            let later = shown(&Word {
                stem: stem * 1.01,
                ..PAY
            });
            let places = changed(&first, &later, &[]);
            assert!(places.is_empty(), "{stem}: {places:?}");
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
                Word {
                    glyphs: &[0, 1],
                    ..word
                },
                Word {
                    ink: [45, 45, 49],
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
