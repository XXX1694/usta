use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App};

use crate::news;
use crate::tokens::space;

const MOMENTS: [u32; 4] = [0, 900, 1_700, 2_600];

pub fn films(cx: &App) -> AnyElement {
    let rows = news::stills(&MOMENTS, cx)
        .into_iter()
        .map(|pictures| h_flex().gap(space::S4).children(pictures));
    v_flex().gap(space::S4).children(rows).into_any_element()
}
