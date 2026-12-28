use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, div, px};

use super::foundations::hex;
use crate::desk;
use crate::fill;
use crate::look::{ActiveLook as _, Material};
use crate::surface::island;
use crate::tokens::{Type, island as sizes, radius, space};

const SHEET: (Pixels, Pixels) = (px(208.), px(132.));
const FIELD: Pixels = px(196.);

fn name_of(material: Material) -> &'static str {
    match material {
        Material::Chrome => "chrome",
        Material::Card => "card",
        Material::Pane => "pane",
        Material::Overlay => "overlay",
    }
}

fn sheet(material: Material, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let fill = cx.look().glass.of(material);
    island(material, cx)
        .w(SHEET.0)
        .h(SHEET.1)
        .p(space::S4)
        .child(
            v_flex()
                .gap(space::S1)
                .child(div().type_body().font_medium().child(name_of(material)))
                .child(
                    div()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(hex(fill)),
                )
                .child(
                    div()
                        .type_meta()
                        .text_color(fill::idle(cx))
                        .child("idle text"),
                )
                .child(
                    div()
                        .type_meta()
                        .text_color(theme.primary)
                        .child("the accent"),
                ),
        )
}

pub fn islands(cx: &App) -> AnyElement {
    let is_glass = desk::of(cx).shows_through();
    let sheets = Material::ALL.map(|material| sheet(material, cx));
    div()
        .relative()
        .h(FIELD)
        .rounded(radius::PANE)
        .overflow_hidden()
        .child(desk::under(is_glass, cx).absolute().inset_0())
        .child(
            h_flex()
                .relative()
                .size_full()
                .px(space::S8)
                .gap(sizes::GAP)
                .children(sheets),
        )
        .into_any_element()
}
