use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App};

use crate::commits::{project_at_work, still};
use crate::theme::layout;
use crate::tokens::space;

pub(super) fn commits(_: &App) -> AnyElement {
    let widths = [
        layout::SIDEBAR_WIDTH,
        layout::SIDEBAR_RANGE.start,
        layout::SIDEBAR_RANGE.end,
    ];
    h_flex()
        .items_start()
        .flex_wrap()
        .gap(space::S8)
        .children(
            widths.into_iter().enumerate().map(|(opened, width)| {
                still(project_at_work(), width - space::S2 * 2., opened + 2)
            }),
        )
        .into_any_element()
}
