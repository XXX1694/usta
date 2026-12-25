use std::collections::HashMap;

use crate::color::Rgb;

const BLACK: Rgb = Rgb::new(0, 0, 0);
const WHITE: Rgb = Rgb::new(255, 255, 255);
const HUNDREDTHS: f32 = 100.0;
const STEPS: u16 = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contrast(u16);

impl Contrast {
    pub fn of(ratio: f32) -> Self {
        Self((ratio.max(0.0) * HUNDREDTHS).round() as u16)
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
    known: HashMap<(Rgb, Rgb), Rgb>,
}

impl Readable {
    pub(crate) fn at_least(least: Contrast) -> Self {
        Self {
            least,
            known: HashMap::new(),
        }
    }

    pub(crate) fn on(&mut self, ink: Rgb, ground: Rgb, sign: char) -> Rgb {
        if self.least == Contrast::default() || fills_its_cell(sign) {
            return ink;
        }
        let least = self.least.ratio();
        let known = self.known.entry((ink, ground));
        *known.or_insert_with(|| moved(ink, ground, least))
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
        let mut readable = Readable::at_least(Contrast::of(4.5));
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
        assert_eq!(
            Readable::at_least(Contrast::default()).on(pale, PAPER, 'a'),
            pale
        );
        let mut readable = Readable::at_least(Contrast::of(4.5));
        assert_eq!(readable.on(pale, PAPER, '█'), pale);
        assert_eq!(readable.on(pale, PAPER, '─'), pale);
    }
}
