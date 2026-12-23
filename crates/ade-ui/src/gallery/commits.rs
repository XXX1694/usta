use ade_git::View;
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
    let log = project_at_work();
    let view = View {
        open: Some("/work/slot-1".into()),
        at_work: vec!["/work/slot-1".into(), "/work/slot-2".into()],
        ..View::default()
    };
    h_flex()
        .items_start()
        .flex_wrap()
        .gap(space::S8)
        .children(
            widths
                .into_iter()
                .enumerate()
                .map(|(opened, width)| still(&log, &view, width - space::S2 * 2., opened + 2)),
        )
        .into_any_element()
}
