use std::rc::Rc;

use gpui_kit::component::Disableable as _;
use gpui_kit::component::command::CommandItem;
use gpui_kit::prelude::*;

use super::rank::Sought;
use super::rows::{Row, Target};

pub(super) fn item(row: &Rc<Row>, lit: Option<&Sought>) -> CommandItem {
    let shown = Rc::clone(row);
    let letters = lit.map(|sought| row.lit(sought)).unwrap_or_default();
    let item = CommandItem::new()
        .label(row.spoken())
        .disabled(matches!(row.target, Target::Nowhere))
        .child(move |window, cx| shown.face.row(&shown.label, &letters, window, cx));
    match row.target {
        Target::Run(action) if lit.is_none() => item.action(action()),
        _ => item,
    }
}
