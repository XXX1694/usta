use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, div};

use super::lanes::Lane;
use super::night::Rung;
use super::sections::Item;
use crate::glance::Glance;
use crate::look::ActiveLook as _;
use crate::sidebar::{Block, Placed as _};
use crate::surface::{Joint, beneath_an_island};

const WHOLE_LETTERS_FROM: f32 = 0.72;

#[derive(Clone)]
pub(super) struct Sheeted {
    room: Pixels,
    tall: Pixels,
    joint: Joint,
    rung: Option<(Rung, Glance)>,
    inked: f32,
}

impl Sheeted {
    pub(super) fn of(item: &Item) -> Self {
        Self {
            room: item.room(),
            tall: item.tall().round(),
            joint: item.joint(),
            rung: None,
            inked: 1.,
        }
    }

    pub(super) fn under(self, item: &Item, glance: Glance) -> Self {
        let rung = match item {
            Item::Rung(rung) => Some((rung.clone(), glance)),
            _ => None,
        };
        Self { rung, ..self }
    }

    fn goes_on(&self) -> bool {
        !self.joint.ends()
    }
}

pub(super) fn filled_up(density: f32, shown: f32) -> f32 {
    if shown >= 1. {
        return 0.;
    }
    let left = (1. - density) / (1. - density * shown).max(f32::EPSILON);
    ((1. - left) / density.max(f32::EPSILON)).clamp(0., 1.)
}

pub(super) fn beneath(sheets: &[Sheeted], shown: f32, cx: &App) -> Option<Div> {
    if sheets.iter().all(|sheet| sheet.joint == Joint::Alone) {
        return None;
    }
    let density = cx.look().glass.card.a;
    let sheets = sheets.iter().map(|sheet| {
        let is_joined = sheet.joint != Joint::Alone;
        let shown = shown * sheet.inked;
        let share = filled_up(density, shown);
        let rung = sheet.rung.as_ref();
        let rung = rung.map(|(rung, glance)| rung.beneath(*glance, shown, cx));
        let under = is_joined.then(|| beneath_an_island(sheet.joint, cx).opacity(share));
        let under = div()
            .relative()
            .w_full()
            .h(sheet.tall)
            .children(under)
            .children(rung);
        div().flex_none().w_full().h(sheet.room).child(under)
    });
    let column = v_flex().absolute().top_0().left_0().right_0();
    Some(column.children(sheets))
}

fn letters(uncovered: Pixels, tall: Pixels) -> f32 {
    let share = uncovered / tall;
    ((share - WHOLE_LETTERS_FROM) / (1. - WHOLE_LETTERS_FROM)).clamp(0., 1.)
}

pub(super) fn inked_by_row(
    sheets: &mut [Sheeted],
    lines: Vec<AnyElement>,
    uncovered: Pixels,
) -> Vec<AnyElement> {
    let mut top = Pixels::ZERO;
    let lines = sheets.iter_mut().zip(lines).map(|(sheet, line)| {
        let here = uncovered - top;
        top += sheet.room;
        if sheet.joint == Joint::Alone {
            return line;
        }
        sheet.inked = letters(here, sheet.tall);
        let line = div().flex_none().w_full().child(line);
        line.opacity(sheet.inked).into_any_element()
    });
    lines.collect()
}

pub(super) fn under_what_shrinks(sheets: &[Sheeted], room: Pixels, cx: &App) -> Option<Div> {
    let natural = whole(sheets);
    let goes_on = sheets.last().is_some_and(Sheeted::goes_on);
    (goes_on && room > natural).then(|| beneath_an_island(Joint::Middle, cx).top(natural))
}

pub(super) fn whole(sheets: &[Sheeted]) -> Pixels {
    let rooms = sheets.iter().map(|sheet| sheet.room);
    rooms.fold(Pixels::ZERO, |total, room| total + room)
}

pub(super) fn left_empty(block: &Block<Item>) -> Vec<(Lane, Vec<Sheeted>)> {
    let mut left: Vec<(Lane, Vec<Sheeted>)> = Vec::new();
    for item in &block.lines {
        let (lane, sheet) = (item.lane(), Sheeted::of(item));
        match left.iter_mut().find(|(known, _)| *known == lane) {
            Some((_, sheets)) => sheets.push(sheet),
            None => left.push((lane, vec![sheet])),
        }
    }
    left
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn a_sheet_keeps_its_density_while_a_row_comes() {
        let density = 0.82;
        for shown in [0., 0.25, 0.5, 0.9, 1.] {
            let beneath = filled_up(density, shown);
            let both = 1. - (1. - density * shown) * (1. - density * beneath);
            assert!((both - density).abs() < 0.001, "{shown}: {both}");
        }
        assert_eq!(filled_up(1., 0.5), 1., "without glass it is there at once");
    }

    #[test]
    fn no_letter_of_a_row_is_seen_while_its_neighbour_still_covers_it() {
        let tall = px(36.);
        assert_eq!(letters(px(0.), tall), 0.);
        assert_eq!(letters(px(25.), tall), 0., "its letters end at 27");
        let half = letters(px(31.), tall);
        assert!(half > 0. && half < 1., "{half}");
        assert_eq!(letters(tall, tall), 1.);
        assert_eq!(letters(tall * 3., tall), 1.);
    }

    #[test]
    fn rows_of_one_heading_join_into_one_sheet() {
        assert_eq!(Joint::at(0, 1), Joint::Alone);
        let three = [0, 1, 2].map(|place| Joint::at(place, 3));
        assert_eq!(three, [Joint::Top, Joint::Middle, Joint::Bottom]);
        assert!(!three[0].ends() && !three[1].ends() && three[2].ends());
    }
}
