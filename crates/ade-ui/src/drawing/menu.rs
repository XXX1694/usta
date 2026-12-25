use ade_draw::{Body, Figure, Part};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::h_flex;
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, AnyElement, Context, Div, ElementId, MouseButton, Role, Window, div, px};

use super::laid::Sheet;
use super::{Opens, export, open_large};
use crate::ids;

pub(super) fn items(menu: PopupMenu, sheet: &Sheet, is_large: bool) -> PopupMenu {
    let (large, copied, saved) = (sheet.clone(), sheet.clone(), sheet.clone());
    let menu = if is_large {
        menu
    } else {
        menu.item(
            PopupMenuItem::new(say::window::open_large())
                .on_click(move |_, window, cx| open_large(&large, window, cx)),
        )
    };
    menu.item(
        PopupMenuItem::new(say::window::copy_as_picture())
            .on_click(move |_, window, cx| export::copy(&copied, window, cx)),
    )
    .item(
        PopupMenuItem::new(say::window::save_as_svg_dots())
            .on_click(move |_, window, cx| export::save(&saved, window, cx)),
    )
}

pub(super) fn button(id: ElementId, sheet: &Sheet, is_large: bool) -> impl IntoElement + use<> {
    let sheet = sheet.clone();
    Button::new(id)
        .ghost()
        .xsmall()
        .icon(IconName::Ellipsis)
        .tooltip(say::window::drawing_actions())
        .dropdown_menu_with_anchor(
            Anchor::TopRight,
            move |menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
                items(menu, &sheet, is_large)
            },
        )
}

pub(super) fn more(drawing: &ElementId, sheet: &Sheet) -> Div {
    h_flex()
        .flex_none()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(button(ids::drawn(drawing, "more"), sheet, false))
}

pub(super) fn places(
    drawing: &ElementId,
    sheet: &Sheet,
    figure: &Figure,
    scale: f32,
    opens: Option<&Opens>,
) -> Vec<AnyElement> {
    let (Some(opens), Body::Diagram(diagram)) = (opens, &sheet.drawing.body) else {
        return Vec::new();
    };
    let nodes = figure.spots.iter().filter_map(|(part, area)| match part {
        Part::Node(ix) => Some((ix, area, diagram.nodes.get(*ix)?.path.clone()?)),
        _ => None,
    });
    nodes
        .map(|(ix, area, path)| {
            let (opens, shown) = (opens.clone(), path.clone());
            div()
                .id(ids::drawn(drawing, format!("node-{ix}")))
                .absolute()
                .left(px(area.x * scale))
                .top(px(area.y * scale))
                .w(px(area.width * scale))
                .h(px(area.height * scale))
                .cursor_pointer()
                .role(Role::Button)
                .aria_label(say::window::open_a_path(&path))
                .tooltip(move |window, cx| Tooltip::new(shown.clone()).build(window, cx))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    opens(&path, window, cx);
                })
                .into_any_element()
        })
        .collect()
}
