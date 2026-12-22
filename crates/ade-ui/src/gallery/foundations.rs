use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, Pixels, Rgba, SharedString, div};

use crate::fill;
use crate::theme::layout;
use crate::tokens::{Type, glow, radius, space};
use crate::widgets::mono;

const SWATCH: Pixels = space::S10;
const BAR_ALPHA: f32 = 0.6;
const SAMPLE: &str = "Currency picker remembers the last choice";

pub fn hex(color: Hsla) -> SharedString {
    let rgba: Rgba = color.into();
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    let base = format!(
        "#{:02x}{:02x}{:02x}",
        byte(rgba.r),
        byte(rgba.g),
        byte(rgba.b)
    );
    if rgba.a < 0.999 {
        format!("{base} {:.0}%", rgba.a * 100.0).into()
    } else {
        base.into()
    }
}

fn surfaces(cx: &App) -> Vec<(&'static str, Hsla)> {
    let theme = cx.theme();
    vec![
        ("fill · inset", fill::inset(cx)),
        ("sidebar", theme.sidebar),
        ("background", theme.background),
        ("fill · card", fill::card(cx)),
        ("popover", theme.popover),
        ("fill · hover", fill::hover(cx)),
        ("fill · selected", fill::selected(cx)),
        ("border", theme.border),
        ("input", theme.input),
        ("switch", theme.switch),
    ]
}

fn inks(cx: &App) -> Vec<(&'static str, Hsla)> {
    let theme = cx.theme();
    vec![
        ("foreground", theme.foreground),
        ("muted_foreground", theme.muted_foreground),
        ("primary", theme.primary),
        ("fill · idle", fill::idle(cx)),
        ("fill · ring", fill::ring(cx)),
        ("fill · waiting", fill::waiting(cx)),
        ("fill · waiting_ring", fill::waiting_ring(cx)),
        ("selection", theme.selection),
        ("link", theme.link),
        ("success", theme.success),
        ("warning", theme.warning),
        ("danger", theme.danger),
    ]
}

fn swatch(name: &'static str, color: Hsla, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .gap(space::S3)
        .w(crate::tokens::width::NAME)
        .child(
            div()
                .size(SWATCH)
                .flex_none()
                .rounded(radius::MD)
                .border_1()
                .border_color(theme.border)
                .bg(color),
        )
        .child(
            v_flex()
                .min_w_0()
                .child(div().type_meta().child(name))
                .child(mono(hex(color), cx).text_color(theme.muted_foreground)),
        )
}

fn swatches(colors: Vec<(&'static str, Hsla)>, cx: &App) -> Div {
    h_flex().flex_wrap().gap(space::S4).children(
        colors
            .into_iter()
            .map(|(name, color)| swatch(name, color, cx)),
    )
}

pub fn colors(cx: &App) -> AnyElement {
    v_flex()
        .gap(space::S6)
        .child(swatches(surfaces(cx), cx))
        .child(swatches(inks(cx), cx))
        .into_any_element()
}

fn type_row(name: &'static str, styled: Div, cx: &App) -> Div {
    h_flex()
        .gap(space::S4)
        .items_baseline()
        .child(
            div()
                .w(crate::tokens::width::FIELD)
                .flex_none()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(name),
        )
        .child(styled.min_w_0().truncate().child(SAMPLE))
}

pub fn typography(cx: &App) -> AnyElement {
    let theme = cx.theme();
    v_flex()
        .gap(space::S3)
        .child(type_row(
            "heading · 22/28",
            div().type_heading().font_semibold(),
            cx,
        ))
        .child(type_row(
            "title · 16/24",
            div().type_title().font_medium(),
            cx,
        ))
        .child(type_row("prose · 15/24", div().type_prose(), cx))
        .child(type_row("body · 14/22", div().type_body(), cx))
        .child(type_row(
            "meta · 13/18",
            div().type_meta().text_color(theme.muted_foreground),
            cx,
        ))
        .child(type_row(
            "caption · 12/16",
            div()
                .type_caption()
                .font_medium()
                .text_color(theme.muted_foreground),
            cx,
        ))
        .child(type_row(
            "code · 13/20",
            div()
                .font_family(theme.mono_font_family.clone())
                .type_code(),
            cx,
        ))
        .into_any_element()
}

fn bar(name: &'static str, length: Pixels, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .gap(space::S4)
        .child(
            div()
                .w(crate::tokens::width::LABEL)
                .flex_none()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(name),
        )
        .child(
            div()
                .h(space::S2)
                .w(length)
                .bg(theme.primary.opacity(BAR_ALPHA)),
        )
        .child(mono(format!("{}", f32::from(length)), cx).text_color(theme.muted_foreground))
}

pub fn spacing(cx: &App) -> AnyElement {
    let steps = [
        ("S0_5", space::S0_5),
        ("S1", space::S1),
        ("S2", space::S2),
        ("S3", space::S3),
        ("S4", space::S4),
        ("S5", space::S5),
        ("S6", space::S6),
        ("S8", space::S8),
        ("S10", space::S10),
        ("S12", space::S12),
        ("ICON_EDGE", space::ICON_EDGE),
    ];
    v_flex()
        .gap(space::S2)
        .children(
            steps
                .into_iter()
                .map(|(name, length)| bar(name, length, cx)),
        )
        .into_any_element()
}

fn tile(name: &'static str, corner: Pixels, cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .gap(space::S2)
        .items_center()
        .child(
            div()
                .size(space::S12)
                .rounded(corner)
                .border_1()
                .border_color(theme.border)
                .bg(fill::card(cx)),
        )
        .child(
            div()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(name),
        )
}

pub fn radii(cx: &App) -> AnyElement {
    h_flex()
        .gap(space::S6)
        .child(tile("MD · 6", radius::MD, cx))
        .child(tile("LG · 8", radius::LG, cx))
        .child(tile("XL · 12", radius::XL, cx))
        .child(tile("full", space::S12, cx))
        .into_any_element()
}

fn lifted(name: &'static str, lift: Vec<gpui_kit::BoxShadow>, cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .gap(space::S3)
        .items_center()
        .child(
            div()
                .w(crate::tokens::width::FIELD)
                .h(space::S12)
                .rounded(radius::LG)
                .border_1()
                .border_color(theme.border)
                .bg(fill::card(cx))
                .shadow(lift),
        )
        .child(
            div()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(name),
        )
}

pub fn elevation(cx: &App) -> AnyElement {
    let theme = cx.theme();
    h_flex()
        .gap(space::S8)
        .p(space::S4)
        .child(lifted("flat", Vec::new(), cx))
        .child(lifted("glow · needs you", glow(fill::waiting(cx)), cx))
        .child(
            v_flex()
                .gap(space::S3)
                .items_center()
                .child(
                    div()
                        .w(crate::tokens::width::FIELD)
                        .h(layout::HAIRLINE)
                        .bg(theme.border),
                )
                .child(
                    div()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child("hairline"),
                ),
        )
        .into_any_element()
}
