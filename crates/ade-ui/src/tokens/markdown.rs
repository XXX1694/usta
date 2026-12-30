use gpui_kit::{Pixels, px};

use super::scale::{Size, at};

pub const HEADINGS: [(Size, Size); 3] =
    [(at(24.), at(32.)), (at(20.), at(28.)), (at(17.), at(27.))];
pub const INLINE_CODE: Size = at(14.4);
pub const CELL: Pixels = px(6.);
pub const CELL_TEXT: Size = at(15.);
