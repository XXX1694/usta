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
const CARD_LIT: (f32, f32) = (0.78, 0.78);
const LAMP: (u32, u32) = (0xffb938, 0xffab1f);
const PANE: (f32, f32) = (0.96, 0.97);
const HAIR: (f32, f32) = (0.13, 0.22);
const HAIR_FIRM: (f32, f32) = (0.42, 0.52);
const SHADOW: (f32, f32) = (0.42, 0.16);
const PLATES: [(f32, f32); 3] = [(0.063, 0.071), (0.11, 0.129), (0.137, 0.157)];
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
    pub card_lit: Hsla,
    pub pane: Hsla,
    pub overlay: Hsla,
    pub hair: Hsla,
    pub shadow: Hsla,
    pub plate: Hsla,
    pub plate_lit: Hsla,
    pub plate_down: Hsla,
    pub lamp: Hsla,
}

fn thin(color: Hsla, share: f32) -> Hsla {
    Hsla { a: share, ..color }
}

fn by_kind<T>(is_dark: bool, (dark, light): (T, T)) -> T {
    match is_dark {
        true => dark,
        false => light,
    }
}

fn by(is_dark: bool, shares: (f32, f32)) -> f32 {
    by_kind(is_dark, shares)
}

impl Glass {
    fn roles(&self) -> [(&'static str, Hsla); 14] {
        [
            ("window", self.window),
            ("clear", self.clear),
            ("field", self.field),
            ("chrome", self.chrome),
            ("card", self.card),
            ("card_lit", self.card_lit),
            ("pane", self.pane),
            ("overlay", self.overlay),
            ("hair", self.hair),
            ("shadow", self.shadow),
            ("plate", self.plate),
            ("plate_lit", self.plate_lit),
            ("plate_down", self.plate_down),
            ("lamp", self.lamp),
        ]
    }

    fn by_rule(ground: &Ground, ink: &Ink, is_dark: bool) -> Self {
        let share = |shares| by(is_dark, shares);
        let (wash, lighter, line, veil) = match is_dark {
            true => (black(), (ground.card, ground.inset), ink.text, white()),
            false => (
                mix(ground.page, black(), WASH_TONE),
                (ground.popover, ground.popover),
                black(),
                black(),
            ),
        };
        let [plate, plate_lit, plate_down] = PLATES.map(|shares| thin(veil, share(shares)));
        Self {
            window: thin(wash, share(WASH)),
            clear: thin(wash, share(WASH_CLEAR)),
            field: mix(ground.page, black(), share(FIELD)),
            chrome: thin(lighter.0, share(CHROME)),
            card: thin(lighter.1, share(CARD)),
            card_lit: thin(lighter.1, share(CARD_LIT)),
            pane: thin(ground.page, share(PANE)),
            overlay: ground.popover,
            hair: thin(line, share(HAIR)),
            shadow: thin(black(), share(SHADOW)),
            plate,
            plate_lit,
            plate_down,
            lamp: rgb(by_kind(is_dark, LAMP)).into(),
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
            card_lit: said("card_lit", usual.card_lit)?,
            pane: said("pane", usual.pane)?,
            overlay: said("overlay", usual.overlay)?,
            hair: said("hair", usual.hair)?,
            shadow: said("shadow", usual.shadow)?,
            plate: said("plate", usual.plate)?,
            plate_lit: said("plate_lit", usual.plate_lit)?,
            plate_down: said("plate_down", usual.plate_down)?,
            lamp: said("lamp", usual.lamp)?,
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

    pub fn solid(&self, material: Material) -> Hsla {
        thin(self.of(material), 1.)
    }

    pub fn beneath(&self, plate: Hsla, material: Material) -> Hsla {
        over(plate, self.solid(material))
    }

    fn firm(self, is_dark: bool) -> Self {
        let at_least = |fill: Hsla, share: f32| thin(fill, fill.a.max(share));
        Self {
            window: thin(self.window, by(is_dark, WASH_FIRM)),
            chrome: at_least(self.chrome, FIRM),
            card: at_least(self.card, FIRM),
            card_lit: at_least(self.card_lit, FIRM),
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

    pub(crate) fn sheets(&self) -> Sheets {
        let fields = behind().map(|desk| over(self.window, desk));
        let on = |fill: Hsla| fields.map(|field| over(fill, field));
        let chrome = on(self.chrome);
        let plated = |plate: Hsla| chrome.map(|sheet| over(plate, sheet));
        let waiting = on(self.pane).into_iter().flat_map(|pane| {
            let unlit = over(self.card_lit, pane);
            let lit = over(self.card_lit, over(self.lamp, pane));
            [unlit, lit]
        });
        let lit: Vec<Hsla> = waiting.collect();
        let rows = |plate: Hsla| lit.iter().map(move |sheet| over(plate, *sheet));
        Sheets {
            plain: [chrome, on(self.card), on(self.pane)].concat(),
            hovered: plated(self.plate).to_vec(),
            held: [plated(self.plate_lit), plated(self.plate_down)].concat(),
            lit_rows: rows(self.plate).collect(),
            lit_held: rows(self.plate_lit).chain(rows(self.plate_down)).collect(),
            lit,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sheets {
    pub plain: Vec<Hsla>,
    pub hovered: Vec<Hsla>,
    pub held: Vec<Hsla>,
    pub lit: Vec<Hsla>,
    pub lit_rows: Vec<Hsla>,
    pub lit_held: Vec<Hsla>,
}

impl Sheets {
    pub(crate) fn plated(&self) -> Vec<Hsla> {
        [self.hovered.as_slice(), self.held.as_slice()].concat()
    }

    pub(crate) fn every(&self) -> Vec<Hsla> {
        [self.plain.as_slice(), &self.plated()].concat()
    }

    pub(crate) fn where_it_waits(&self) -> Vec<Hsla> {
        [&self.lit[..], &self.lit_rows[..], &self.lit_held[..]].concat()
    }

    pub(crate) fn under_a_pill(&self) -> Vec<Hsla> {
        [&self.plain[..], &self.lit[..], &self.lit_rows[..]].concat()
    }

    pub(crate) fn under_a_sign(&self) -> Vec<Hsla> {
        [self.every(), self.where_it_waits()].concat()
    }
}

pub(crate) fn behind() -> [Hsla; 4] {
    [
        white(),
        black(),
        rgb(PICTURE.0).into(),
        rgb(PICTURE.1).into(),
    ]
}

pub(super) fn seen(look: &Look, desk: Desk) -> Look {
    let mut seen = look.clone();
    seen.glass = look.glass.seen(desk, look.is_dark);
    let sheets = desk.shows_through().then(|| seen.glass.sheets());
    let least = desk.eyes.more_contrast.then_some(pairs::HIGH);
    if sheets.is_some() || least.is_some() {
        pairs::lifted(&mut seen, &sheets.unwrap_or_default(), least);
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
mod tests;
