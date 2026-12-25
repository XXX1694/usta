use ade_draw::Ink;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, Rgba};

use crate::fill;
use crate::look::ActiveLook as _;

pub(crate) fn ink(ink: Ink, cx: &App) -> Hsla {
    let theme = cx.theme();
    match ink {
        Ink::Ground => theme.background,
        Ink::Inset => fill::inset(cx),
        Ink::Hairline => theme.border,
        Ink::Edge => cx.look().drawn.edge,
        Ink::Line | Ink::Idle => fill::idle(cx),
        Ink::Text => theme.foreground,
        Ink::Quiet => theme.muted_foreground,
        Ink::Accent => theme.ring,
        Ink::Series(at) => {
            let series = cx.look().drawn.series;
            series[usize::from(at).min(series.len() - 1)]
        }
    }
}

pub(super) fn hex(ink_of: Ink, cx: &App) -> String {
    written(ink(ink_of, cx))
}

pub(super) fn written(colour: Hsla) -> String {
    let Rgba { r, g, b, .. } = colour.into();
    let part = |share: f32| (share.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", part(r), part(g), part(b))
}
