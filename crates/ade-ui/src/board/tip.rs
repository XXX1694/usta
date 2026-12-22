use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyView, App, SharedString, Window, div};

use crate::tokens::board;

pub(super) fn tip(
    words: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let words = words.into();
    move |window, cx| {
        let words = words.clone();
        Tooltip::element(move |_, _| div().max_w(board::TIP).child(words.clone())).build(window, cx)
    }
}
