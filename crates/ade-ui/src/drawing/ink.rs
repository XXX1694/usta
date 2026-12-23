use ade_draw::Ink;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, Rgba, rgb};

use crate::fill;
use crate::theme::drawn;

pub(crate) fn ink(ink: Ink, cx: &App) -> Hsla {
    let theme = cx.theme();
    match ink {
        Ink::Ground => theme.background,
        Ink::Inset => fill::inset(cx),
        Ink::Hairline => theme.border,
        Ink::Edge => rgb(drawn::EDGE).into(),
        Ink::Line | Ink::Idle => fill::idle(cx),
        Ink::Text => theme.foreground,
        Ink::Quiet => theme.muted_foreground,
        Ink::Accent => theme.primary,
        Ink::Series(at) => {
            let last = drawn::SERIES.len() - 1;
            rgb(drawn::SERIES[usize::from(at).min(last)]).into()
        }
    }
}

pub(super) fn hex(ink_of: Ink, cx: &App) -> String {
    let Rgba { r, g, b, .. } = ink(ink_of, cx).into();
    let part = |share: f32| (share.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", part(r), part(g), part(b))
}
