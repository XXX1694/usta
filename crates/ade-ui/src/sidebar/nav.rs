use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{Action, App, Div, Role, Stateful, Window, div};

use crate::fill;
use crate::focus::Keyboard as _;
use crate::key_caps::first_keys;
use crate::surface::chrome_row;
use crate::tokens::{Type, size};
use crate::widgets::{ROW_GROUP, glyph};

pub(super) fn nav_row(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    selected: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let bright = cx.theme().foreground;
    chrome_row(id, selected, |_, _| (), window, cx)
        .group(ROW_GROUP)
        .role(Role::Button)
        .aria_label(label)
        .keyboard_stop(cx)
        .type_body()
        .text_color(if selected {
            cx.theme().foreground
        } else {
            cx.theme().muted_foreground
        })
        .when(selected, |row| row.font_medium())
        .hover(|row| row.text_color(bright))
        .child(glyph(icon, size::ICON.px(), selected, cx))
        .child(div().flex_1().min_w_0().truncate().child(label))
}

pub(super) fn keys(action: &dyn Action, window: &Window, cx: &App) -> Option<Div> {
    first_keys(action, window).map(|keys| {
        div()
            .flex_none()
            .type_caption()
            .text_color(fill::idle(cx))
            .child(keys)
    })
}

pub(super) fn hint(action: &dyn Action, window: &Window, cx: &App) -> Option<Div> {
    keys(action, window, cx).map(|keys| {
        keys.text_color(fill::idle_lit(cx))
            .invisible()
            .group_hover(ROW_GROUP, |hint| hint.visible())
    })
}
