use gpui_kit::{Pixels, px};

use super::Side;
use crate::session::sheet::Sheet;
use crate::tokens::{field, sheet, space};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub side: Side,
    pub from: f32,
    pub to: f32,
    pub above: f32,
    pub dawn: f32,
    pub fade: f32,
}

impl Zone {
    fn between(side: Side, from: Pixels, to: Pixels) -> Option<Self> {
        let (from, to) = (f32::from(from), f32::from(to));
        (to - from >= f32::from(field::LEAST)).then_some(Self {
            side,
            from,
            to,
            above: 0.,
            dawn: 0.,
            fade: f32::from(field::FADE),
        })
    }

    pub(super) fn across(width: Pixels) -> Self {
        Self {
            side: Side::Left,
            from: 0.,
            to: f32::from(width),
            above: 0.,
            dawn: 0.,
            fade: f32::from(width),
        }
    }

    pub(super) fn ink(&self, at: f32) -> f32 {
        let depth = match self.side {
            Side::Left => self.to - at,
            Side::Right => at - self.from,
        };
        let fade = (self.to - self.from).min(self.fade).max(1.0);
        (depth / fade).clamp(0.0, 1.0)
    }

    pub(super) fn rise(&self, top: f32) -> f32 {
        if self.dawn <= 0. {
            return 1.;
        }
        ((top - self.above) / self.dawn).clamp(0.0, 1.0)
    }

    pub(super) fn holds(&self, at: f32) -> bool {
        let reach = f32::from(field::RADIUS);
        at > self.from - reach && at < self.to + reach
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Columns {
    pub left: Pixels,
    pub center: Pixels,
    pub panel: Option<Pixels>,
}

pub fn beside_text(columns: Columns, blank: bool) -> Vec<Zone> {
    let Columns {
        left,
        center,
        panel,
    } = columns;
    let page = Sheet::of(center);
    let text = left + page.text_left(center);
    let notes = left + (text - sheet::GAP - left) * field::NOTES_SHARE;
    let before = Zone::between(Side::Left, left + field::MARGIN, notes);
    let after = match panel {
        Some(_) if !blank => None,
        Some(panel) => {
            let edge = left + center + panel - field::MARGIN;
            Zone::between(Side::Right, edge - panel * field::PANEL_SHARE, edge)
        }
        None => Zone::between(
            Side::Right,
            text + sheet::MEASURE + sheet::EDGE,
            left + center - field::MARGIN,
        ),
    };
    before.into_iter().chain(after).collect()
}

pub fn beside_nothing(columns: Columns, blank: bool) -> Vec<Zone> {
    let Columns { left, center, .. } = columns;
    let from = left + field::MARGIN;
    let before = Zone::between(Side::Left, from, from + center * field::PANEL_SHARE);
    let after = beside_text(columns, blank)
        .into_iter()
        .filter(|zone| zone.side == Side::Right);
    before.into_iter().chain(after).collect()
}

pub fn beside_page(columns: Columns, page: Pixels) -> Vec<Zone> {
    let Columns { left, center, .. } = columns;
    let free = (center - page).max(px(0.)) / 2.;
    let before = Zone::between(Side::Left, left + field::MARGIN, left + free + space::S8);
    let after = Zone::between(
        Side::Right,
        left + center - free,
        left + center - field::MARGIN,
    );
    before.into_iter().chain(after).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grain_stays_out_of_the_text() {
        let open = Columns {
            left: px(264.),
            center: px(1176.),
            panel: None,
        };
        let text = 264. + f32::from(Sheet::of(px(1176.)).text_left(px(1176.)));
        for zone in beside_text(open, false) {
            assert!(zone.to < text || zone.from > text + f32::from(sheet::MEASURE));
        }
        assert_eq!(beside_text(open, false).len(), 2);
    }

    #[test]
    fn ink_grows_towards_the_edge_of_the_paper() {
        let zone = Zone {
            side: Side::Left,
            from: 0.,
            to: 100.,
            above: 0.,
            dawn: 50.,
            fade: 100.,
        };
        assert!(zone.rise(10.) < zone.rise(40.));
        assert!(zone.ink(10.) > zone.ink(80.));
        assert_eq!(zone.ink(100.), 0.);
    }
}
