use ade_draw::{Picture, Shade};
use gpui_kit::{Hsla, Rgba};

use super::{Look, usual};

const LEVELS: f32 = 255.0;
const GREY: u8 = 12;
const NEAR: u8 = 14;

fn bytes(colour: Hsla) -> [u8; 3] {
    let colour = Rgba::from(colour);
    [colour.r, colour.g, colour.b].map(|part| (part * LEVELS).round() as u8)
}

pub fn page_of_the_usual() -> [u8; 3] {
    bytes(usual().ground.page)
}

fn hues(look: &Look) -> Vec<Hsla> {
    let words = match look.is_dark {
        true => look.state.waits,
        false => look.state.waits_pressed,
    };
    let known = [
        look.accent.agent,
        words,
        look.state.failed,
        look.state.passed,
    ];
    known.into_iter().chain(look.drawn.series).collect()
}

fn ladder(look: &Look) -> [Hsla; 10] {
    [
        look.ground.page,
        look.ground.inset,
        look.ground.card,
        look.ground.hover,
        look.line.hair,
        look.drawn.edge,
        look.line.field,
        look.ink.idle,
        look.drawn.note,
        look.ink.text,
    ]
}

fn level([red, green, blue]: [u8; 3]) -> f32 {
    (f32::from(red) + f32::from(green) + f32::from(blue)) / 3.0
}

fn between(from: [u8; 3], to: [u8; 3], share: f32) -> [u8; 3] {
    let part = |ix: usize| {
        let (from, to) = (f32::from(from[ix]), f32::from(to[ix]));
        (from + (to - from) * share).round() as u8
    };
    [part(0), part(1), part(2)]
}

fn grey(shade: [u8; 3], look: &Look) -> [u8; 3] {
    let (known, worn) = (ladder(usual()).map(bytes), ladder(look).map(bytes));
    let at = level(shade);
    let above = known.iter().position(|step| level(*step) >= at);
    match above {
        None => worn[worn.len() - 1],
        Some(0) => worn[0],
        Some(step) => {
            let (low, high) = (level(known[step - 1]), level(known[step]));
            let share = (at - low) / (high - low).max(1.0);
            between(worn[step - 1], worn[step], share)
        }
    }
}

fn is_near(one: [u8; 3], other: [u8; 3]) -> bool {
    one.iter()
        .zip(other)
        .all(|(one, other)| one.abs_diff(other) <= NEAR)
}

fn turned(shade: Shade, look: &Look) -> Option<Shade> {
    let [red, green, blue, seen] = shade;
    let shade = [red, green, blue];
    let spread = shade.iter().max()? - shade.iter().min()?;
    let [red, green, blue] = if spread <= GREY {
        grey(shade, look)
    } else {
        let known = hues(usual()).into_iter().map(bytes);
        let at = known.into_iter().position(|hue| is_near(hue, shade))?;
        bytes(*hues(look).get(at)?)
    };
    Some([red, green, blue, seen])
}

fn in_the_colours_of(look: &Look, picture: &Picture) -> Option<Picture> {
    picture.tinted(&|shade| turned(shade, look))
}

pub struct Placed {
    pub picture: Picture,
    pub ground: Option<Hsla>,
}

pub fn place(look: &Look, picture: Picture) -> Placed {
    if look.id == usual().id {
        return Placed {
            picture,
            ground: None,
        };
    }
    match in_the_colours_of(look, &picture) {
        Some(picture) => Placed {
            picture,
            ground: None,
        },
        None => Placed {
            picture,
            ground: (!look.is_dark).then(|| usual().ground.page),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::{named, ready};

    fn shade(colour: Hsla) -> Shade {
        let [red, green, blue] = bytes(colour);
        [red, green, blue, u8::MAX]
    }

    #[test]
    fn what_an_agent_is_told_to_use_becomes_a_role_of_every_look() {
        let told = [0x05, 0x14, 0x9b, 0xed].map(|level| [level, level, level, u8::MAX]);
        for look in ready() {
            let [page, card, note, text] = told.map(|shade| turned(shade, look));
            assert_eq!(page, Some(shade(look.ground.page)), "{}", look.id);
            assert_eq!(card, Some(shade(look.ground.card)), "{}", look.id);
            assert_eq!(note, Some(shade(look.drawn.note)), "{}", look.id);
            assert_eq!(text, Some(shade(look.ink.text)), "{}", look.id);
            let accent = turned([0x2d, 0xdc, 0xc8, 0x80], look);
            let [red, green, blue] = bytes(look.accent.agent);
            assert_eq!(accent, Some([red, green, blue, 0x80]), "{}", look.id);
        }
    }

    #[test]
    fn a_grey_between_two_roles_stays_between_them() {
        let light = named("light").unwrap();
        let [level, ..] = turned([0x80, 0x80, 0x80, u8::MAX], light).unwrap();
        let (dark, pale) = (bytes(light.ink.idle)[0], bytes(light.line.field)[0]);
        assert!(
            (dark.min(pale)..=dark.max(pale)).contains(&level),
            "{level}"
        );
    }

    #[test]
    fn a_colour_of_its_own_is_nobody_s_role() {
        let light = named("light").unwrap();
        assert_eq!(turned([0xff, 0x88, 0x00, u8::MAX], light), None);
    }

    #[test]
    fn a_drawing_wears_the_look_and_only_a_foreign_one_keeps_its_plate() {
        let picture = |stroke: &str| Picture {
            svg: format!("<svg><path stroke=\"{stroke}\"/></svg>"),
            width: 9.0,
            height: 9.0,
        };
        for look in ready() {
            let own = place(look, picture("#ededed"));
            assert_eq!(own.ground, None, "{}", look.id);
            assert_eq!(own.picture == picture("#ededed"), look.id == "black");
            let foreign = place(look, picture("#ff8800"));
            assert_eq!(foreign.picture, picture("#ff8800"), "{}", look.id);
            assert_eq!(foreign.ground.is_some(), !look.is_dark, "{}", look.id);
        }
    }
}
