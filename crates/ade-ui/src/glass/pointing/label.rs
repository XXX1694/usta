use ade_devices::Part;
use ade_devices::live::Area;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Bounds, Pixels, SharedString, TestSupportExt, div};

use super::face::placed;
use super::{kind_of, shape};
use crate::glass::draw::Laid;
use crate::ids;
use crate::tokens::{Type, radius, space};

pub(super) fn words_of(part: &Part) -> (Option<SharedString>, SharedString) {
    let kind = match part.is_private {
        true => say::point::covered(kind_of(&part.role)),
        false => kind_of(&part.role).to_owned(),
    };
    let name = Some(part.name.clone()).filter(|name| !name.is_empty());
    (name.map(SharedString::from), kind.into())
}

fn top_of(picture: Bounds<Pixels>, framed: Bounds<Pixels>) -> Pixels {
    let (tall, away) = (shape::LABEL_TALL, shape::LABEL_AWAY);
    let inset = shape::LABEL_INSET;
    let is_below = framed.bottom() + away + tall <= picture.bottom() - inset;
    let is_above = framed.top() - away - tall >= picture.top() + inset;
    match (is_below, is_above) {
        (true, _) => framed.bottom() + away,
        (false, true) => framed.top() - away - tall,
        (false, false) => framed.bottom() - away - tall,
    }
}

pub(super) fn label(
    part: &Part,
    laid: &Laid,
    area: Area,
    room: Bounds<Pixels>,
    cx: &App,
) -> AnyElement {
    let (picture, framed) = (laid.picture, placed(laid, area));
    let inset = shape::LABEL_INSET;
    let edge = picture.left() + inset;
    let (name, kind) = words_of(part);
    let theme = cx.theme();
    let words = h_flex()
        .id(ids::POINTED_LABEL)
        .flex_none()
        .h(shape::LABEL_TALL)
        .max_w(room.right() - inset - edge)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .bg(theme.popover)
        .border_1()
        .border_color(theme.input)
        .type_note()
        .children(name.map(|name| {
            div()
                .id(ids::POINTED_NAME)
                .flex_none()
                .max_w_full()
                .truncate()
                .text_color(theme.foreground)
                .child(name)
                .test_support()
        }))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(theme.muted_foreground)
                .child(kind),
        )
        .test_support();
    let before = div()
        .w(framed.left().max(edge) - room.left())
        .min_w(edge - room.left());
    h_flex()
        .absolute()
        .left_0()
        .top(top_of(picture, framed) - room.top())
        .w(picture.right() - inset - room.left())
        .h(shape::LABEL_TALL)
        .child(before)
        .child(words)
        .into_any_element()
}
