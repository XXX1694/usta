use gpui_kit::{Pixels, px};

pub const DOT: Pixels = px(3.);
pub const GAP: Pixels = px(2.);
pub const SIDE: Pixels = px(13.);
pub const ACROSS: usize = 3;
pub const UNLIT: f32 = 0.22;
pub const DIPS_TO: f32 = 0.25;
pub const DIP_ENDS: f32 = 0.6;
pub const NEXT_DOT: f32 = 0.07;

pub mod pill {
    use gpui_kit::{Pixels, px};

    pub const HEIGHT: Pixels = px(20.);
    pub const PAD: Pixels = px(8.);
    pub const GAP: Pixels = px(5.);
}

pub fn lit_at(at: f32, dot: usize) -> f32 {
    let at = (at - dot as f32 * NEXT_DOT).rem_euclid(1.0);
    let half = DIP_ENDS / 2.;
    let dip = 1.0 - DIPS_TO;
    match at {
        at if at < half => 1.0 - dip * (at / half),
        at if at < DIP_ENDS => DIPS_TO + dip * ((at - half) / half),
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dot_dips_once_a_turn_and_the_next_one_follows_it() {
        assert_eq!(lit_at(0., 0), 1.0);
        assert!((lit_at(DIP_ENDS / 2., 0) - DIPS_TO).abs() < 0.001);
        assert_eq!(lit_at(DIP_ENDS, 0), 1.0);
        assert_eq!(lit_at(0.9, 0), 1.0);
        assert!((lit_at(DIP_ENDS / 2. + NEXT_DOT, 1) - DIPS_TO).abs() < 0.001);
        let never_dark = (0..100).all(|step| lit_at(step as f32 / 100., 4) >= DIPS_TO);
        assert!(never_dark, "a lit dot never falls to an unlit one");
        let (dip, unlit) = (DIPS_TO, UNLIT);
        assert!(dip > unlit, "a dot that dips is still lit");
        assert_eq!(DOT * 3. + GAP * 2., SIDE);
    }
}
