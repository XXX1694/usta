use std::cell::{Cell, RefCell};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Pixels, Window, canvas, rems};

use super::rows::Section;
use crate::theme::layout;
use crate::tokens::space;

const STILL_FRAMES: u8 = 3;
const ROUNDING: f32 = 1.;
const KIT_ROW_PAD: f32 = 0.375;

#[derive(Default)]
pub(super) struct Fit {
    bottoms: RefCell<Vec<Pixels>>,
    tall: Cell<Option<Pixels>>,
    still: Cell<u8>,
    rows: Cell<u64>,
    has_settled: Cell<bool>,
}

fn print_of(shown: &[Section]) -> u64 {
    let mut print = DefaultHasher::new();
    for section in shown {
        section.title.hash(&mut print);
        let rows = section.rows.iter();
        rows.for_each(|row| row.label.hash(&mut print));
    }
    print.finish()
}

fn shorter(tall: Pixels, edge: Pixels, bottoms: &[Pixels], pad: Pixels) -> Option<Pixels> {
    let round = Pixels::from(ROUNDING);
    let ends = bottoms.iter().map(|bottom| *bottom + pad);
    let mut last = None::<Pixels>;
    let mut is_cut = false;
    for end in ends {
        match end <= edge + round {
            true => last = Some(last.map_or(end, |last| last.max(end))),
            false => is_cut = true,
        }
    }
    let left = edge - last?;
    let hangs = is_cut || left > space::S1 + round;
    (hangs && left > round).then(|| tall - left)
}

impl Fit {
    pub(super) fn tall_for(&self, shown: &[Section]) -> Pixels {
        let print = print_of(shown);
        if self.rows.replace(print) != print {
            self.tall.set(None);
            self.still.set(0);
        }
        self.tall
            .get()
            .unwrap_or_else(|| layout::PALETTE_HEIGHT.px())
    }

    pub(super) fn has_settled(&self) -> bool {
        self.has_settled.get()
    }

    pub(super) fn row(self: &Rc<Self>) -> impl IntoElement + use<> {
        let fit = Rc::clone(self);
        canvas(
            move |bounds, _, _| fit.bottoms.borrow_mut().push(bounds.bottom()),
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub(super) fn edge(self: &Rc<Self>) -> impl IntoElement + use<> {
        let fit = Rc::clone(self);
        canvas(
            move |bounds, window, cx| {
                let bottoms = fit.bottoms.take();
                if bottoms.is_empty() && !fit.has_settled.replace(true) {
                    window.defer(cx, |window, _| window.refresh());
                }
                if bottoms.is_empty() || fit.still.get() >= STILL_FRAMES {
                    return;
                }
                fit.settles(bounds.top(), &bottoms, window);
                window.defer(cx, |window, _| window.refresh());
            },
            |_, (), _, _| {},
        )
        .w_full()
        .h_0()
    }

    fn settles(&self, edge: Pixels, bottoms: &[Pixels], window: &Window) {
        let tall = self
            .tall
            .get()
            .unwrap_or_else(|| layout::PALETTE_HEIGHT.px());
        let pad = rems(KIT_ROW_PAD).to_pixels(window.rem_size());
        match shorter(tall, edge, bottoms, pad) {
            Some(shorter) => {
                self.tall.set(Some(shorter));
                self.still.set(0);
            }
            None => {
                self.still.set(self.still.get() + 1);
                self.has_settled.set(true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn the_list_ends_where_its_last_whole_row_ends() {
        let rows = [px(30.), px(66.), px(102.), px(138.)];
        let cut = shorter(px(120.), px(120.), &rows, px(6.));
        assert_eq!(cut, Some(px(108.)), "the third row ends at 108");
        let whole = shorter(px(420.), px(148.), &rows, px(6.));
        assert_eq!(whole, None, "what fits is left as it is");
        let a_heading = shorter(px(130.), px(130.), &rows[..3], px(6.));
        assert_eq!(a_heading, Some(px(108.)), "half a heading leaves as well");
        assert_eq!(shorter(px(100.), px(20.), &rows, px(6.)), None);
    }
}
