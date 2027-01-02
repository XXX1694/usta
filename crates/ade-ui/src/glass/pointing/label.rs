use ade_devices::Part;
use ade_devices::live::Area;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Bounds, Pixels, SharedString, TestSupportExt, Window, div};

use super::face::placed;
use super::{kind_of, shape};
use crate::glass::draw::Laid;
use crate::ids;
use crate::names::Script;
use crate::theme::layout;
use crate::tokens::{Type, face, radius, space};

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

fn left_of(
    room: Bounds<Pixels>,
    picture: Bounds<Pixels>,
    framed: Bounds<Pixels>,
    wide: Pixels,
) -> Pixels {
    let inset = shape::LABEL_INSET;
    let edge = picture.left() + inset;
    let inside = (picture.right() - inset - wide).max(edge);
    let begins = framed.left().max(edge).min(inside);
    let last = room.right() - inset - wide;
    begins.min(last).max(room.left() + inset)
}

fn width_of(name: Option<&str>, kind: &str, window: &Window, cx: &App) -> Pixels {
    let script = Script::words(face::NOTE.px()).tabular();
    let name = name.map(|name| script.reaches(name, window, cx).ceil() + space::S2);
    let kind = script.reaches(kind, window, cx).ceil();
    name.unwrap_or_default() + kind + (space::S2 + layout::HAIRLINE) * 2.
}

pub(super) fn label(
    part: &Part,
    laid: &Laid,
    area: Area,
    room: Bounds<Pixels>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let (picture, framed) = (laid.picture, placed(laid, area));
    let (name, kind) = words_of(part);
    let keeps_the_kind = part.is_private;
    let most = room.size.width - shape::LABEL_INSET * 2.;
    let wide = width_of(name.as_deref(), &kind, window, cx).min(most);
    let theme = cx.theme();
    h_flex()
        .id(ids::POINTED_LABEL)
        .absolute()
        .left(left_of(room, picture, framed, wide) - room.left())
        .top(top_of(picture, framed) - room.top())
        .h(shape::LABEL_TALL)
        .max_w(most)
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
                .map(|name| match keeps_the_kind {
                    true => name.min_w_0(),
                    false => name.flex_none().max_w_full(),
                })
                .truncate()
                .text_color(theme.foreground)
                .child(name)
                .test_support()
        }))
        .child(
            div()
                .id(ids::POINTED_KIND)
                .map(|kind| match keeps_the_kind {
                    true => kind.flex_none(),
                    false => kind.min_w_0(),
                })
                .truncate()
                .text_color(theme.muted_foreground)
                .child(kind)
                .test_support(),
        )
        .test_support()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px};

    use super::*;

    fn at(left: f32, right: f32) -> Bounds<Pixels> {
        Bounds::from_corners(point(px(left), px(0.)), point(px(right), px(100.)))
    }

    #[test]
    fn the_chip_leaves_a_small_picture_on_both_sides_before_it_is_cut() {
        let (room, picture, field) = (at(0., 300.), at(100., 200.), at(120., 190.));
        let left = |wide| left_of(room, picture, field, px(wide));
        assert_eq!(left(40.), px(120.), "where the element begins");
        assert_eq!(left(80.), px(112.), "inside the picture");
        assert_eq!(left(150.), px(108.), "past its right edge");
        assert_eq!(left(220.), px(72.), "past its left edge too");
        assert_eq!(left(284.), px(8.), "the whole panel");
    }
}
