use std::collections::HashMap;

use ade_core::{SessionId, TaskSession, Worn};
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Canvas, Global, Hsla, Pixels, Window, canvas, fill, point, size};

use crate::look::ActiveLook as _;
use crate::tokens::sign::{ACROSS, DOT, GAP, SIDE, UNLIT, lit_at};

pub const INKS: usize = ade_core::worn::INKS as usize;
const SHAPES: [u16; ade_core::worn::SHAPES as usize] = [
    0b010_111_010,
    0b111_010_010,
    0b101_010_101,
    0b111_101_111,
    0b100_110_111,
    0b101_101_111,
    0b111_100_100,
    0b010_010_111,
    0b110_010_011,
    0b111_101_101,
    0b011_110_011,
    0b101_111_101,
];
const DOTS: usize = ACROSS * ACROSS;

#[derive(Default)]
struct Known(HashMap<SessionId, Worn>);

impl Global for Known {}

pub fn learn(session: &TaskSession, cx: &mut App) {
    let worn = Worn::of(session);
    let known = cx.default_global::<Known>();
    if known.0.get(&session.id) != Some(&worn) {
        known.0.insert(session.id, worn);
    }
}

fn worn_by(session: SessionId, cx: &App) -> Worn {
    let known = cx.try_global::<Known>();
    let known = known.and_then(|known| known.0.get(&session).copied());
    known.unwrap_or_else(|| Worn::by_its_id(session))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dots {
    pub ink: usize,
    pub lit: u16,
}

impl From<Worn> for Dots {
    fn from(worn: Worn) -> Self {
        Self {
            ink: usize::from(worn.ink) % INKS,
            lit: SHAPES[usize::from(worn.dots) % SHAPES.len()],
        }
    }
}

pub fn dots_of(session: SessionId, cx: &App) -> Dots {
    worn_by(session, cx).into()
}

pub fn ink_of(session: SessionId, cx: &App) -> Hsla {
    dots_of(session, cx).ink(cx)
}

pub fn word_of(session: SessionId, cx: &App) -> Hsla {
    cx.look().session_words[dots_of(session, cx).ink]
}

pub fn sign_of(session: SessionId, runs_at: Option<f32>) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let dots = dots_of(session, cx);
            dots.paint(bounds, dots.ink(cx), runs_at, window);
        },
    )
    .flex_none()
    .size(SIDE)
}

impl Dots {
    pub fn ink(self, cx: &App) -> Hsla {
        cx.look().sessions.inks[self.ink % INKS]
    }

    pub fn is_lit(self, dot: usize) -> bool {
        self.lit >> (DOTS - 1 - dot) & 1 == 1
    }

    fn shown(self, dot: usize, runs_at: Option<f32>) -> f32 {
        match (self.is_lit(dot), runs_at) {
            (false, _) => UNLIT,
            (true, None) => 1.0,
            (true, Some(at)) => lit_at(at, dot),
        }
    }

    fn paint(self, bounds: Bounds<Pixels>, ink: Hsla, runs_at: Option<f32>, window: &mut Window) {
        let corner = bounds.center() - point(SIDE / 2., SIDE / 2.);
        for dot in 0..DOTS {
            let (across, down) = ((dot % ACROSS) as f32, (dot / ACROSS) as f32);
            let step = DOT + GAP;
            let place = Bounds::new(corner + point(step * across, step * down), size(DOT, DOT));
            let ink = ink.opacity(self.shown(dot, runs_at));
            window.paint_quad(fill(place, ink).corner_radii(DOT / 2.));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use gpui_kit::Rgba;

    use super::*;
    use crate::look;

    #[test]
    fn a_session_keeps_its_colour_and_its_dots_and_every_sign_is_used() {
        let known = SessionId::new();
        let by_id = |id: SessionId| Dots::from(Worn::by_its_id(id));
        assert_eq!(by_id(known), by_id(known));
        let signs: HashSet<Dots> = (0..4000).map(|_| by_id(SessionId::new())).collect();
        assert_eq!(signs.len(), INKS * SHAPES.len());
        let shapes: HashSet<u16> = SHAPES.into_iter().collect();
        assert_eq!(shapes.len(), SHAPES.len(), "no shape is there twice");
        for shape in SHAPES {
            assert!(shape < 1 << DOTS, "{shape:b} has nine dots");
            assert!(shape.count_ones() >= 4, "{shape:b} is seen as a shape");
        }
        let plus = Dots {
            ink: 0,
            lit: SHAPES[0],
        };
        let lit: Vec<bool> = (0..DOTS).map(|dot| plus.is_lit(dot)).collect();
        let t = true;
        assert_eq!(lit, [false, t, false, t, t, t, false, t, false]);
        assert_eq!(
            (plus.shown(0, Some(0.3)), plus.shown(1, None)),
            (UNLIT, 1.0)
        );
    }

    #[test]
    fn no_session_wears_the_colour_of_a_question_of_a_failure_or_of_a_neighbour() {
        let hue = |color: Hsla| color.h * 360.;
        let apart = |one: Hsla, other: Hsla| {
            let apart = (hue(one) - hue(other)).abs();
            apart.min(360. - apart)
        };
        for look in look::ready() {
            let inks = look.sessions.inks;
            let taken = [look.state.waits, look.state.failed];
            for (at, ink) in inks.into_iter().enumerate() {
                for state in taken {
                    let far = apart(ink, state);
                    assert!(far > 25., "{}: {ink:?} is {far} from {state:?}", look.id);
                }
                let green = apart(ink, look.state.passed);
                assert!(green > 25., "{}: {ink:?} reads as passed", look.id);
                for other in &inks[at + 1..] {
                    let far = apart(ink, *other);
                    assert!(far > 25., "{}: two sessions look alike, {far}", look.id);
                }
                let Rgba { r, g, b, .. } = ink.into();
                let spread = r.max(g).max(b) - r.min(g).min(b);
                assert!(spread > 0.2, "{}: {ink:?} is no colour", look.id);
            }
        }
    }
}
