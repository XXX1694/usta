use ade_release::Release;

const BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0100_0000_01b3;
const GOLDEN: u64 = 0x9e37_79b9_7f4a_7c15;
const FIRST: u64 = 0xbf58_476d_1ce4_e5b9;
const SECOND: u64 = 0x94d0_49bb_1331_11eb;
const KEPT_BITS: u32 = 24;
const PATTERNS: [Pattern; 5] = [
    Pattern::Plain,
    Pattern::Bars,
    Pattern::Tip,
    Pattern::Side,
    Pattern::Girdle,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Plain,
    Bars,
    Tip,
    Side,
    Girdle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Back,
    Front,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Notch {
    pub side: Side,
    pub at: f32,
    pub open: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Traits {
    pub barbs: usize,
    pub slope: f32,
    pub width: f32,
    pub lean: f32,
    pub belly: f32,
    pub point: f32,
    pub bend: f32,
    pub pattern: Pattern,
    pub notches: Vec<Notch>,
}

struct Lot(u64);

impl Lot {
    fn of(words: &str) -> Self {
        let mixed = |hash: u64, byte: u8| (hash ^ u64::from(byte)).wrapping_mul(PRIME);
        Self(words.bytes().fold(BASIS, mixed))
    }

    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(GOLDEN);
        let mut drawn = self.0;
        drawn = (drawn ^ (drawn >> 30)).wrapping_mul(FIRST);
        drawn = (drawn ^ (drawn >> 27)).wrapping_mul(SECOND);
        drawn ^= drawn >> 31;
        (drawn >> (u64::BITS - KEPT_BITS)) as f32 / (1_u32 << KEPT_BITS) as f32
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }

    fn whole(&mut self, low: usize, high: usize) -> usize {
        low + (self.next() * (high - low + 1) as f32) as usize
    }
}

impl Traits {
    pub fn of(release: &Release) -> Self {
        let mut lot = Lot::of(&release.tag());
        let mut traits = Self {
            barbs: lot.whole(9, 14),
            slope: lot.between(0.11, 0.2),
            width: lot.between(15.0, 19.0),
            lean: lot.between(0.62, 0.82),
            belly: lot.between(0.62, 0.95),
            point: lot.between(0.55, 0.9),
            bend: lot.between(-4.0, 5.0),
            pattern: PATTERNS[release.place_in_the_row() % PATTERNS.len()],
            notches: Vec::new(),
        };
        for index in 0..lot.whole(2, 3) {
            let side = match index {
                0 => Side::Back,
                1 => Side::Front,
                _ if lot.next() < 0.5 => Side::Back,
                _ => Side::Front,
            };
            let low = match index {
                0 => 0.34,
                1 => 0.56,
                _ => 0.2,
            };
            traits.notches.push(Notch {
                side,
                at: lot.between(low, low + 0.2),
                open: lot.between(0.05, 0.085),
            });
        }
        traits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEAR: f32 = 0.000_01;

    fn traits(tag: &str) -> Traits {
        Traits::of(&Release::tagged(tag).unwrap())
    }

    fn is_near(found: f32, wanted: f32) -> bool {
        (found - wanted).abs() < NEAR
    }

    #[test]
    fn a_number_gives_the_feather_that_was_drawn_for_it() {
        let mut lot = Lot::of("0.6.0");
        assert_eq!(lot.0, 0xcbb2_b5b0_f058_b1c9);
        for wanted in [0.337_975, 0.618_399, 0.307_734] {
            assert!(is_near(lot.next(), wanted), "{wanted}");
        }
        let drawn = traits("v0.6.0");
        assert_eq!((drawn.barbs, drawn.pattern), (11, Pattern::Side));
        assert!(is_near(drawn.slope, 0.165_656));
        assert!(is_near(drawn.bend, 3.971_426));
        let notches: Vec<(Side, bool)> = drawn
            .notches
            .iter()
            .zip([0.455_036, 0.688_362])
            .map(|(notch, wanted)| (notch.side, is_near(notch.at, wanted)))
            .collect();
        assert_eq!(notches, [(Side::Back, true), (Side::Front, true)]);

        let beta = traits("v0.6.0-beta.31");
        assert_eq!((beta.barbs, beta.pattern), (13, Pattern::Girdle));
        assert_eq!(beta.notches.len(), 3);
        assert_eq!(beta.notches[2].side, Side::Front);
        assert!(is_near(beta.notches[2].at, 0.297_862));
    }

    #[test]
    fn two_builds_in_a_row_never_look_alike() {
        for build in 1..60 {
            let tag = |build: u32| traits(&format!("v0.6.0-beta.{build}")).pattern;
            assert_ne!(tag(build), tag(build + 1), "{build}");
        }
    }
}
