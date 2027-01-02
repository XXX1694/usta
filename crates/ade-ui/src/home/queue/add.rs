use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, TestSupportExt, Window};

use super::super::keys::{Keys, Spot};
use super::super::line::{part_frame, sign};
use crate::cockpit::Cockpit;
use crate::surface::Joint;
use crate::tokens::{Type, size};
use crate::widgets::inline_icon;
use crate::{fill, ids, new_task};

pub(in crate::home) fn add_task(
    cockpit: &Entity<Cockpit>,
    keys: &Keys,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (spot, opens) = (Spot::AddTask, cockpit.clone());
    let told = say::queue::add();
    let press = move |window: &mut Window, cx: &mut App| new_task::open(&opens, window, cx);
    let row = h_flex().id(ids::QUEUE_ADD).size_full();
    let row = keys
        .walkable(row, spot, told.into(), press, cx)
        .cursor_pointer()
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(sign(inline_icon(IconName::Plus).text_color(fill::idle(cx))))
        .child(told)
        .test_support()
        .map(|row| keys.stop(spot, row, cx));
    let frame = ids::QUEUE_ADD_LINE.into();
    part_frame(
        frame,
        Joint::Bottom,
        size::ROW_LG.px(),
        keys,
        spot,
        window,
        cx,
    )
    .child(row)
    .into_any_element()
}
