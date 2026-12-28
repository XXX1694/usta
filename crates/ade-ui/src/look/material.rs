use gpui_kit::{Background, Hsla, black, linear_color_stop, linear_gradient, rgb, white};

use super::file::{Mistake, Source, Written as _};
use super::pairs;
use super::shade::over;
use super::{Ground, Ink, Look};
use crate::desk::{Desk, StandIn};
use crate::tokens::mix;

const GROUP: &str = "glass";
const WASH: (f32, f32) = (0.62, 0.55);
const WASH_CLEAR: (f32, f32) = (0.5, 0.42);
const WASH_FIRM: (f32, f32) = (0.86, 0.88);
const WASH_TONE: f32 = 0.08;
const FIELD: (f32, f32) = (0.6, 0.065);
const CHROME: (f32, f32) = (0.78, 0.82);
const CARD: (f32, f32) = (0.82, 0.86);
const PANE: (f32, f32) = (0.96, 0.97);
const HAIR: (f32, f32) = (0.13, 0.22);
const HAIR_FIRM: (f32, f32) = (0.42, 0.52);
const SHADOW: (f32, f32) = (0.42, 0.16);
const FIRM: f32 = 0.97;
const FIRMEST: f32 = 0.99;
const PICTURE: (u32, u32) = (0x1d3fae, 0xe07a3a);
const PICTURE_TURN: f32 = 215.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    Chrome,
    Card,
    Pane,
    Overlay,
}

impl Material {
    pub const ALL: [Material; 4] = [
        Material::Chrome,
        Material::Card,
        Material::Pane,
        Material::Overlay,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glass {
    pub window: Hsla,
    pub clear: Hsla,
    pub field: Hsla,
    pub chrome: Hsla,
    pub card: Hsla,
    pub pane: Hsla,
    pub overlay: Hsla,
    pub hair: Hsla,
    pub shadow: Hsla,
}

fn thin(color: Hsla, share: f32) -> Hsla {
    Hsla { a: share, ..color }
}

fn by(is_dark: bool, shares: (f32, f32)) -> f32 {
    match is_dark {
        true => shares.0,
        false => shares.1,
    }
}

impl Glass {
    fn roles(&self) -> [(&'static str, Hsla); 9] {
        [
            ("window", self.window),
            ("clear", self.clear),
            ("field", self.field),
            ("chrome", self.chrome),
            ("card", self.card),
            ("pane", self.pane),
            ("overlay", self.overlay),
            ("hair", self.hair),
            ("shadow", self.shadow),
        ]
    }

    fn by_rule(ground: &Ground, ink: &Ink, is_dark: bool) -> Self {
        let share = |shares| by(is_dark, shares);
        let (wash, lighter, line) = match is_dark {
            true => (black(), (ground.card, ground.inset), ink.text),
            false => (
                mix(ground.page, black(), WASH_TONE),
                (ground.popover, ground.popover),
                black(),
            ),
        };
        Self {
            window: thin(wash, share(WASH)),
            clear: thin(wash, share(WASH_CLEAR)),
            field: mix(ground.page, black(), share(FIELD)),
            chrome: thin(lighter.0, share(CHROME)),
            card: thin(lighter.1, share(CARD)),
            pane: thin(ground.page, share(PANE)),
            overlay: ground.popover,
            hair: thin(line, share(HAIR)),
            shadow: thin(black(), share(SHADOW)),
        }
    }

    pub(super) fn read(
        from: &Source,
        base: Option<&Self>,
        (ground, ink): (&Ground, &Ink),
        is_dark: bool,
    ) -> Result<Self, Mistake> {
        let has_a_page_of_its_own = from.maybe::<Hsla>("ground", "page")?.is_some();
        let usual = match base.filter(|_| !has_a_page_of_its_own) {
            Some(base) => *base,
            None => Self::by_rule(ground, ink, is_dark),
        };
        let said = |role: &'static str, usual: Hsla| -> Result<Hsla, Mistake> {
            Ok(from.maybe(GROUP, role)?.unwrap_or(usual))
        };
        Ok(Self {
            window: said("window", usual.window)?,
            clear: said("clear", usual.clear)?,
            field: said("field", usual.field)?,
            chrome: said("chrome", usual.chrome)?,
            card: said("card", usual.card)?,
            pane: said("pane", usual.pane)?,
            overlay: said("overlay", usual.overlay)?,
            hair: said("hair", usual.hair)?,
            shadow: said("shadow", usual.shadow)?,
        })
    }

    pub(super) fn write(&self) -> String {
        let roles = self.roles();
        let roles = roles.map(|(role, color)| format!("{role} = {}", color.write()));
        format!("[{GROUP}]\n{}", roles.join("\n"))
    }

    #[cfg(test)]
    pub(super) fn colours(&self) -> Vec<(String, Hsla)> {
        let roles = self.roles();
        roles
            .map(|(role, color)| (format!("{GROUP}.{role}"), color))
            .to_vec()
    }

    pub fn of(&self, material: Material) -> Hsla {
        match material {
            Material::Chrome => self.chrome,
            Material::Card => self.card,
            Material::Pane => self.pane,
            Material::Overlay => self.overlay,
        }
    }

    fn firm(self, is_dark: bool) -> Self {
        let at_least = |fill: Hsla, share: f32| thin(fill, fill.a.max(share));
        Self {
            window: thin(self.window, by(is_dark, WASH_FIRM)),
            chrome: at_least(self.chrome, FIRM),
            card: at_least(self.card, FIRM),
            pane: at_least(self.pane, FIRMEST),
            hair: thin(self.hair, by(is_dark, HAIR_FIRM)),
            ..self
        }
    }

    fn seen(self, desk: Desk, is_dark: bool) -> Self {
        let seen = match desk.is_clear() {
            true => Self {
                window: self.clear,
                ..self
            },
            false => self,
        };
        match desk.eyes.more_contrast {
            true => seen.firm(is_dark),
            false => seen,
        }
    }

    pub(crate) fn sheets(&self) -> Vec<Hsla> {
        let desks = [white(), black()].map(|desk| over(self.window, desk));
        let islands = [self.chrome, self.card, self.pane];
        let on = |desk: Hsla| islands.map(move |island| over(island, desk));
        desks.into_iter().flat_map(on).collect()
    }
}

pub(super) fn seen(look: &Look, desk: Desk) -> Look {
    let mut seen = look.clone();
    seen.glass = look.glass.seen(desk, look.is_dark);
    let sheets = match desk.shows_through() {
        true => seen.glass.sheets(),
        false => Vec::new(),
    };
    let least = desk.eyes.more_contrast.then_some(pairs::HIGH);
    if !sheets.is_empty() || least.is_some() {
        pairs::lifted(&mut seen, &sheets, least);
        seen.highlighter = crate::code::highlighter(seen.code);
    }
    seen
}

pub fn stand_in(desk: StandIn) -> Background {
    match desk {
        StandIn::White => white().into(),
        StandIn::Black => black().into(),
        StandIn::Picture => linear_gradient(
            PICTURE_TURN,
            linear_color_stop(rgb(PICTURE.0), 0.),
            linear_color_stop(rgb(PICTURE.1), 1.),
        ),
    }
}

#[cfg(test)]
mod tests {
    use ade_core::Glass as Stop;

    use super::super::shade::ratio;
    use super::super::{ready, usual};
    use super::*;
    use crate::desk::{Behind, Eyes};

    const PARTS: f32 = 1.3;

    fn desks() -> Vec<Desk> {
        let stops = [Stop::Tinted, Stop::Clear];
        let eyes = [false, true].map(|more_contrast| Eyes {
            less_clear: false,
            more_contrast,
        });
        let all = stops.into_iter().flat_map(|stop| {
            eyes.map(|eyes| Desk {
                behind: Behind::Blurred,
                stop,
                eyes,
            })
        });
        all.collect()
    }

    #[test]
    fn the_two_drawn_looks_say_their_glass_and_the_others_get_it_by_the_rule() {
        let black = usual();
        assert_eq!(super::super::hex(black.glass.window), "#0000009e");
        assert_eq!(super::super::hex(black.glass.pane), "#050505f5");
        for look in ready() {
            let glass = look.glass;
            assert_eq!(glass.overlay.a, 1.0, "{} covers what it lies on", look.id);
            assert_eq!(glass.field.a, 1.0, "{} has a field of its own", look.id);
            assert!(glass.window.a < glass.chrome.a, "{}", look.id);
            assert!(glass.clear.a < glass.window.a, "{}", look.id);
            assert!(glass.chrome.a < glass.card.a, "{}", look.id);
            assert!(glass.card.a < glass.pane.a, "{}", look.id);
            assert!(glass.pane.a < 1.0, "{}", look.id);
            assert_eq!(thin(glass.pane, 1.), look.ground.page, "{}", look.id);
        }
    }

    #[test]
    fn the_hairline_parts_an_island_from_the_field_and_from_its_own_fill() {
        let mut all = desks();
        all.push(Desk::default());
        let mut lost = Vec::new();
        for look in ready() {
            for desk in &all {
                let glass = seen(look, *desk).glass;
                let fields = match desk.shows_through() {
                    true => [white(), black()].map(|behind| over(glass.window, behind)),
                    false => [glass.field; 2],
                };
                for field in fields {
                    for island in [glass.chrome, glass.card, glass.pane] {
                        let fill = over(island, field);
                        let hair = over(glass.hair, fill);
                        let parts = ratio(hair, field).min(ratio(hair, fill));
                        if parts < PARTS {
                            lost.push(format!("{} {desk:?}: {parts:.2}", look.id));
                        }
                    }
                }
            }
        }
        assert!(lost.is_empty(), "{}", lost.join("\n"));
    }

    #[test]
    fn every_ink_reads_on_every_island_over_a_white_and_over_a_black_desktop() {
        for look in ready() {
            for desk in desks() {
                let seen = seen(look, desk);
                let least = match desk.eyes.more_contrast {
                    true => pairs::HIGH,
                    false => pairs::least_of_text(look),
                };
                let (amber, word) = match seen.is_dark {
                    true => (least, seen.state.waits),
                    false => (pairs::MARK, seen.state.waits_pressed),
                };
                let inks = [
                    ("text", seen.ink.text, least),
                    ("soft text", seen.ink.soft, least),
                    ("quiet text", seen.ink.quiet, least),
                    ("idle text", seen.ink.idle, least),
                    ("the accent", seen.accent.agent, least),
                    ("amber", seen.state.waits, amber),
                    ("a word in amber", word, least),
                    ("red", seen.state.failed, least),
                    ("green", seen.state.passed, least),
                    ("plain code", seen.code.text, least),
                    ("a comment", seen.code.comment, least),
                    ("a mark", seen.accent.mark, pairs::MARK),
                    ("a control", seen.ink.control, pairs::MARK),
                    ("the edge of a field", seen.line.field, pairs::MARK),
                ];
                for sheet in seen.glass.sheets() {
                    for (name, ink, least) in inks {
                        let found = ratio(ink, sheet);
                        let told = format!("{} {desk:?}", look.id);
                        assert!(found >= least, "{told}: {name} is {found:.2} on {sheet:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn without_glass_no_ink_moves_and_more_contrast_firms_the_islands() {
        for look in ready() {
            let plain = seen(look, Desk::default());
            assert_eq!(plain.ink, look.ink, "{}", look.id);
            assert_eq!(plain.glass, look.glass, "{}", look.id);
            let firm = seen(
                look,
                Desk {
                    behind: Behind::Blurred,
                    stop: Stop::Tinted,
                    eyes: Eyes {
                        less_clear: false,
                        more_contrast: true,
                    },
                },
            );
            assert!(firm.glass.pane.a >= FIRMEST && firm.glass.chrome.a >= FIRM);
            assert!(firm.glass.hair.a > look.glass.hair.a);
            assert!(firm.glass.window.a > look.glass.window.a);
        }
    }

    #[test]
    fn a_theme_of_ones_own_gets_its_glass_from_its_own_page() {
        let text = "format = 1\nname = \"Navy\"\nbase = \"black\"\n[ground]\npage = \"#0a1030\"\n";
        let own = super::super::own::Own::read("navy", text).ok().unwrap();
        assert_eq!(super::super::hex(own.look.glass.pane), "#0a1030f5");
        let kept = "format = 1\nname = \"Mine\"\nbase = \"black\"\n[glass]\nhair = \"#ffffff40\"\n";
        let own = super::super::own::Own::read("mine", kept).ok().unwrap();
        assert_eq!(super::super::hex(own.look.glass.hair), "#ffffff40");
        assert_eq!(own.look.glass.pane, usual().glass.pane);
    }
}
