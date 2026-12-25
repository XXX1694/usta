use std::collections::HashMap;

use crate::color::Rgb;

const BLACK: Rgb = Rgb::new(0, 0, 0);
const WHITE: Rgb = Rgb::new(255, 255, 255);
const HUNDREDTHS: f32 = 100.0;
const NO_CONTRAST: f32 = 1.0;
const ON_A_FILL: f32 = 7.0;
const STEPS: u16 = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contrast(u16);

impl Contrast {
    pub fn of(ratio: f32) -> Self {
        match ratio > NO_CONTRAST {
            true => Self((ratio * HUNDREDTHS).round() as u16),
            false => Self::default(),
        }
    }

    fn ratio(self) -> f32 {
        f32::from(self.0) / HUNDREDTHS
    }
}

fn linear(channel: u8) -> f32 {
    let channel = f32::from(channel) / 255.0;
    match channel <= 0.040_45 {
        true => channel / 12.92,
        false => ((channel + 0.055) / 1.055).powf(2.4),
    }
}

fn luminance(color: Rgb) -> f32 {
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

pub(crate) fn contrast(one: Rgb, other: Rgb) -> f32 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

fn towards(from: Rgb, to: Rgb, step: u16) -> Rgb {
    let part = |from: u8, to: u8| {
        let (from, to) = (u32::from(from), u32::from(to));
        let (step, all) = (u32::from(step), u32::from(STEPS));
        u8::try_from((from * (all - step) + to * step) / all).unwrap_or(u8::MAX)
    };
    Rgb::new(part(from.r, to.r), part(from.g, to.g), part(from.b, to.b))
}

pub(crate) fn third_towards(from: Rgb, to: Rgb) -> Rgb {
    towards(from, to, STEPS / 3)
}

pub(crate) fn is_light(ground: Rgb) -> bool {
    contrast(BLACK, ground) > contrast(WHITE, ground)
}

fn moved(ink: Rgb, ground: Rgb, least: f32) -> Rgb {
    if contrast(ink, ground) >= least {
        return ink;
    }
    let far = match is_light(ground) {
        true => BLACK,
        false => WHITE,
    };
    let (mut near, mut enough) = (0, STEPS);
    while near + 1 < enough {
        let middle = near + (enough - near) / 2;
        match contrast(towards(ink, far, middle), ground) >= least {
            true => enough = middle,
            false => near = middle,
        }
    }
    towards(ink, far, enough)
}

pub(crate) struct Readable {
    least: Contrast,
    page: Rgb,
    known: HashMap<(Rgb, Rgb), Rgb>,
}

impl Readable {
    pub(crate) fn at_least(least: Contrast, page: Rgb) -> Self {
        Self {
            least,
            page,
            known: HashMap::new(),
        }
    }

    pub(crate) fn on(&mut self, ink: Rgb, ground: Rgb, sign: char) -> Rgb {
        if self.least == Contrast::default() || fills_its_cell(sign) {
            return ink;
        }
        let least = self.least.ratio();
        let clear = match ground == self.page {
            true => least,
            false => least.max(ON_A_FILL),
        };
        let known = self.known.entry((ink, ground));
        *known.or_insert_with(|| match contrast(ink, ground) >= least {
            true => ink,
            false => moved(ink, ground, clear),
        })
    }
}

fn fills_its_cell(sign: char) -> bool {
    matches!(sign, '\u{2500}'..='\u{259f}' | '\u{e0b0}'..='\u{e0d4}')
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAPER: Rgb = Rgb::new(245, 245, 245);
    const NIGHT: Rgb = Rgb::new(5, 5, 5);

    #[test]
    fn a_pale_colour_is_moved_only_as_far_as_it_must() {
        let mut readable = Readable::at_least(Contrast::of(4.5), PAPER);
        for pale in [
            Rgb::new(230, 230, 120),
            Rgb::new(180, 220, 255),
            WHITE,
            PAPER,
        ] {
            let ink = readable.on(pale, PAPER, 'a');
            let found = contrast(ink, PAPER);
            assert!((4.5..4.8).contains(&found), "{pale:?} {ink:?} {found}");
        }
        let dark = Rgb::new(20, 20, 60);
        assert_eq!(readable.on(dark, PAPER, 'a'), dark);
        assert!(contrast(readable.on(dark, NIGHT, 'a'), NIGHT) >= 4.5);
    }

    #[test]
    fn without_a_limit_and_in_drawn_lines_nothing_moves() {
        let pale = Rgb::new(230, 230, 120);
        for ratio in [0.0, 1.0] {
            let mut free = Readable::at_least(Contrast::of(ratio), PAPER);
            assert_eq!(free.on(pale, PAPER, 'a'), pale);
            assert!(free.known.is_empty(), "nothing is looked up");
        }
        let mut readable = Readable::at_least(Contrast::of(4.5), PAPER);
        assert_eq!(readable.on(pale, PAPER, '█'), pale);
        assert_eq!(readable.on(pale, PAPER, '─'), pale);
    }

    #[test]
    fn a_word_that_is_lost_on_a_filled_row_is_brought_well_out_of_it() {
        let mut readable = Readable::at_least(Contrast::of(4.5), PAPER);
        let (maroon, ink) = (Rgb::new(95, 0, 0), Rgb::new(26, 26, 26));
        assert!(contrast(readable.on(ink, maroon, 'a'), maroon) >= 7.0);
        let clear = Rgb::new(200, 200, 200);
        assert!(contrast(clear, maroon) > 4.5);
        assert_eq!(readable.on(clear, maroon, 'a'), clear);
    }
}
