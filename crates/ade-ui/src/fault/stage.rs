use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity};

use super::{Fault, Notice};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{size, space};
use crate::widgets::brand_mark;

pub(crate) fn alone(fault: Fault, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
    let notice = Notice::new(ids::HISTORY, fault, cockpit).alone();
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .px(space::S6)
        .pb(size::HEAD)
        .gap(space::S8)
        .child(brand_mark(size::TILE.px(), cx))
        .child(v_flex().w_full().max_w(layout::STAGE_WIDTH).child(notice))
}
