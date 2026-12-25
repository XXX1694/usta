use ade_core::Tone;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div};

use crate::fill;
use crate::tokens::size;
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
