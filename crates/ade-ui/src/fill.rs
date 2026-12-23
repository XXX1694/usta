use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, rgb};

use crate::theme::{device, diff, ink};
use crate::tokens::{
    ADDED_ALPHA, FINGER_ALPHA, FINGER_EDGE_ALPHA, IDLE_MIX, REMOVED_ALPHA, RING_ALPHA, SOFT_MIX,
    mix,
};

pub fn card(cx: &App) -> Hsla {
    cx.theme().group_box
}

pub fn soft(cx: &App) -> Hsla {
    let theme = cx.theme();
    mix(theme.muted_foreground, theme.foreground, SOFT_MIX)
}

pub fn inset(cx: &App) -> Hsla {
    cx.theme().muted
}

pub fn hover(cx: &App) -> Hsla {
    cx.theme().list_hover
}

pub fn menu_row(cx: &App) -> Hsla {
    cx.theme().accent
}

pub fn pressed(cx: &App) -> Hsla {
    cx.theme().button_active
}

pub fn selected(cx: &App) -> Hsla {
    cx.theme().tab_active
}

pub fn ring(cx: &App) -> Hsla {
    cx.theme().ring.opacity(RING_ALPHA)
}

pub fn waiting(cx: &App) -> Hsla {
    cx.theme().warning
}

pub fn waiting_ring(cx: &App) -> Hsla {
    waiting(cx).opacity(RING_ALPHA)
}

pub fn idle(cx: &App) -> Hsla {
    let theme = cx.theme();
    mix(theme.background, theme.muted_foreground, IDLE_MIX)
}

pub fn control() -> Hsla {
    rgb(ink::CONTROL).into()
}

pub fn off() -> Hsla {
    rgb(ink::OFF).into()
}

pub fn idle_lit(cx: &App) -> Hsla {
    cx.theme().muted_foreground
}

pub fn added() -> Hsla {
    Hsla::from(rgb(diff::ADDED)).opacity(ADDED_ALPHA)
}

pub fn removed() -> Hsla {
    Hsla::from(rgb(diff::REMOVED)).opacity(REMOVED_ALPHA)
}

pub fn bezel() -> Hsla {
    rgb(device::BEZEL).into()
}

pub fn finger() -> Hsla {
    Hsla::from(rgb(device::FINGER)).opacity(FINGER_ALPHA)
}

pub fn finger_edge() -> Hsla {
    Hsla::from(rgb(device::FINGER_EDGE)).opacity(FINGER_EDGE_ALPHA)
}
