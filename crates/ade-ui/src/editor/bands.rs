use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::component::input::{EditorState, LineDecoration, LineDecorationProvider};
use gpui_kit::{App, Context, Entity};

use crate::fill;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Band {
    pub(super) rows: Range<usize>,
    pub(super) is_front: bool,
}

#[derive(Default)]
pub(super) struct Bands(RefCell<Vec<Band>>);

impl LineDecorationProvider for Bands {
    fn line_decorations(&self, rows: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        let bands = self.0.borrow();
        let here = bands.iter().flat_map(|band| {
            let ink = match band.is_front {
                true => fill::selected(cx),
                false => fill::card(cx),
            };
            let seen = band.rows.start.max(rows.start)..band.rows.end.min(rows.end);
            seen.map(move |row| LineDecoration::new(row).with_background(ink))
        });
        here.collect()
    }
}

impl Bands {
    pub(super) fn under(field: &Entity<EditorState>, cx: &mut App) -> Rc<Self> {
        let bands = Rc::new(Self::default());
        let given = Rc::clone(&bands);
        field.update(cx, |field, cx| {
            field.create_line_decorations_collection(given, cx);
        });
        bands
    }

    pub(super) fn are<T>(
        &self,
        bands: Vec<Band>,
        field: &Entity<EditorState>,
        cx: &mut Context<T>,
    ) {
        if *self.0.borrow() != bands {
            self.0.replace(bands);
            field.update(cx, |_, cx| cx.notify());
        }
    }
}
