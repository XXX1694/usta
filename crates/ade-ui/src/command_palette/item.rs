use std::rc::Rc;

use gpui_kit::component::Disableable as _;
use gpui_kit::component::command::CommandItem;
use gpui_kit::prelude::*;
use gpui_kit::div;

use super::fit::Fit;
use super::rank::Sought;
use super::rows::{Row, Target};

pub(super) fn item(row: &Rc<Row>, lit: Option<&Sought>, fit: &Rc<Fit>) -> CommandItem {
    let shown = Rc::clone(row);
    let fit = Rc::clone(fit);
    let letters = lit.map(|sought| row.lit(sought)).unwrap_or_default();
    let item = CommandItem::new()
        .label(row.spoken())
        .disabled(matches!(row.target, Target::Nowhere))
        .child(move |window, cx| {
            let face = shown.face.row(&shown.label, &letters, window, cx);
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .child(face)
                .child(fit.row())
        });
    match row.target {
        Target::Run(action) if lit.is_none() => item.action(action()),
        _ => item,
    }
}
