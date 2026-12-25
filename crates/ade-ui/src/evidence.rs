use ade_core::{Evidence, Tone};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, div};

use crate::fill;
use crate::tokens::{Type, size, space};
use crate::widgets::inline_icon;

pub(crate) fn sign(tone: Tone, cx: &App) -> Div {
    let theme = cx.theme();
    let (icon, ink) = match tone {
        Tone::Proven => (IconName::Check, theme.success),
        Tone::Open => (IconName::Square, fill::idle(cx)),
        Tone::Unable => (IconName::Minus, fill::idle(cx)),
        Tone::Failed => (IconName::X, theme.danger),
    };
    h_flex()
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(inline_icon(icon).text_color(ink))
}

pub(crate) fn note(evidence: Evidence, cx: &App) -> Div {
    let line = SharedString::from(evidence.line);
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .type_meta()
        .text_color(cx.theme().foreground)
        .child(sign(evidence.tone, cx))
        .child(div().flex_1().min_w_0().child(line))
}
