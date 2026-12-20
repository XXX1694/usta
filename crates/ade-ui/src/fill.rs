use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla};

use crate::tokens::RING_ALPHA;

pub fn hover(cx: &App) -> Hsla {
    cx.theme().accent
}

pub fn selected(cx: &App) -> Hsla {
    cx.theme().tab_active
}

pub fn ring(cx: &App) -> Hsla {
    cx.theme().ring.opacity(RING_ALPHA)
}
