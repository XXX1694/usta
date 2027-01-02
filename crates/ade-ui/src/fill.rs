use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla};

use crate::look::{self, ActiveLook as _};
use crate::tokens::share;

pub fn card(cx: &App) -> Hsla {
    cx.theme().group_box
}

pub fn soft(cx: &App) -> Hsla {
    cx.look().ink.soft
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
    cx.theme().ring.opacity(cx.look().accent.ring)
}

pub fn waiting(cx: &App) -> Hsla {
    cx.theme().warning
}

pub fn waiting_word(cx: &App) -> Hsla {
    match cx.look().is_dark {
        true => waiting(cx),
        false => cx.theme().warning_active,
    }
}

pub fn waiting_ring(cx: &App) -> Hsla {
    waiting(cx).opacity(cx.look().accent.ring)
}

pub fn idle(cx: &App) -> Hsla {
    cx.look().ink.idle
}

pub fn at_rest(cx: &App) -> Hsla {
    cx.look().ink.at_rest
}

pub fn control(cx: &App) -> Hsla {
    cx.look().ink.control
}

pub fn off(cx: &App) -> Hsla {
    cx.look().ink.off
}

pub fn idle_lit(cx: &App) -> Hsla {
    cx.theme().muted_foreground
}

pub fn just_changed(left: f32, cx: &App) -> Hsla {
    cx.theme().primary.opacity(share::JUST_CHANGED * left)
}

pub fn the_rest(cx: &App) -> Hsla {
    cx.theme().muted_foreground.opacity(share::THE_REST)
}

pub fn found(cx: &App) -> Hsla {
    cx.theme().foreground.opacity(share::FOUND)
}

pub fn found_here(cx: &App) -> Hsla {
    cx.theme().foreground.opacity(share::FOUND_HERE)
}

pub fn added(cx: &App) -> Hsla {
    cx.look().diff.added
}

pub fn crashed(cx: &App) -> Hsla {
    cx.theme().danger.opacity(share::CRASHED)
}

pub fn removed(cx: &App) -> Hsla {
    cx.look().diff.removed
}

pub fn on_bezel(cx: &App) -> Hsla {
    match cx.look().is_dark {
        true => cx.theme().muted_foreground,
        false => look::usual().ink.quiet,
    }
}

pub fn bezel(cx: &App) -> Hsla {
    cx.look().device.bezel
}

pub fn finger(cx: &App) -> Hsla {
    cx.look().device.finger
}

pub fn finger_edge(cx: &App) -> Hsla {
    cx.look().device.finger_edge
}
