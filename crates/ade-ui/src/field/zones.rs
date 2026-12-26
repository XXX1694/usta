use gpui_kit::{Pixels, px};

use super::Side;
use crate::session::sheet::Sheet;
use crate::tokens::{field, sheet, space};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub side: Side,
    pub from: f32,
    pub to: f32,
    pub fade: f32,
}

impl Zone {
    fn between(side: Side, from: Pixels, to: Pixels) -> Option<Self> {
        let (from, to) = (f32::from(from), f32::from(to));
        (to - from >= f32::from(field::LEAST)).then_some(Self {
            side,
            from,
            to,
            fade: f32::from(field::FADE),
        })
    }

    pub(super) fn ink(&self, at: f32) -> f32 {
        let depth = match self.side {
            Side::Left => self.to - at,
            Side::Right => at - self.from,
        };
        let fade = (self.to - self.from).min(self.fade).max(1.0);
        (depth / fade).clamp(0.0, 1.0)
    }

    pub(super) fn ink_of_a_word(&self, (first, end): (usize, usize), cell: f32) -> f32 {
        let from = self.from + first as f32 * cell;
        let to = self.from + end as f32 * cell;
        self.ink(from).min(self.ink(to))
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

pub fn beside_text(columns: Columns) -> Vec<Zone> {
    if columns.panel.is_some() {
        return Vec::new();
    }
    let Columns { left, center, .. } = columns;
    let page = Sheet::of(center);
    let text = left + page.text_left(center);
    let notes = left + (text - sheet::GAP - left) * field::NOTES_SHARE;
    let before = Zone::between(Side::Left, left + field::MARGIN, notes);
    let after = Zone::between(
        Side::Right,
        text + sheet::MEASURE + sheet::EDGE,
        left + center - field::MARGIN,
    );
    before.into_iter().chain(after).collect()
}

pub fn beside_nothing(columns: Columns) -> Vec<Zone> {
    if columns.panel.is_some() {
        return Vec::new();
    }
    let Columns { left, center, .. } = columns;
    let from = left + field::MARGIN;
    let text = left + Sheet::of(center).text_left(center) - sheet::GAP;
    let to = text.min(from + center * field::NOTHING_SHARE);
    let before = Zone::between(Side::Left, from, to);
    let after = beside_text(columns)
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
        for zone in beside_text(open) {
            assert!(zone.to < text || zone.from > text + f32::from(sheet::MEASURE));
        }
        assert_eq!(beside_text(open).len(), 2);
        let beside_the_panel = Columns {
            center: px(696.),
            panel: Some(px(480.)),
            ..open
        };
        assert!(beside_text(beside_the_panel).is_empty());
        assert!(beside_nothing(beside_the_panel).is_empty());
        assert_eq!(beside_nothing(open).len(), 2);
    }

    #[test]
    fn beside_an_empty_chat_the_grain_ends_before_the_question_or_is_not_there() {
        for (left, center) in [(264., 616.), (0., 880.), (264., 736.), (264., 1_176.)] {
            let columns = Columns {
                left: px(left),
                center: px(center),
                panel: None,
            };
            let text = left + f32::from(Sheet::of(px(center)).text_left(px(center)));
            for zone in beside_nothing(columns) {
                let is_clear = zone.to < text || zone.from > text + sheet::MEASURE.points();
                assert!(is_clear, "{center}: {zone:?} at {text}");
            }
        }
        let small = Columns {
            left: px(264.),
            center: px(616.),
            panel: None,
        };
        assert!(beside_nothing(small).is_empty());
    }

    #[test]
    fn a_word_is_faint_as_a_whole() {
        let zone = Zone {
            side: Side::Right,
            from: 0.,
            to: 100.,
            fade: 100.,
        };
        assert_eq!(zone.ink_of_a_word((0, 5), 10.), 0.);
        assert_eq!(zone.ink_of_a_word((4, 9), 10.), 0.4);
    }

    #[test]
    fn ink_grows_towards_the_edge_of_the_paper() {
        let zone = Zone {
            side: Side::Left,
            from: 0.,
            to: 100.,
            fade: 100.,
        };
        assert!(zone.ink(10.) > zone.ink(80.));
        assert_eq!(zone.ink(100.), 0.);
    }
}
