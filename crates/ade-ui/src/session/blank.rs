use ade_core::TaskSession;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity};

use crate::cockpit::Cockpit;
use crate::ids;

const IN_TERMINAL: &str = "This session runs in the Terminal tab.";
const NOTHING_LEFT: &str = "This session left no messages.";

pub(super) fn blank(cockpit: &Entity<Cockpit>, session: &TaskSession, cx: &App) -> AnyElement {
    let cockpit = cockpit.clone();
    let running = session.is_active();
    v_flex()
        .flex_1()
        .min_h_0()
        .items_center()
        .justify_center()
        .gap_3()
        .text_color(cx.theme().muted_foreground)
        .child(if running { IN_TERMINAL } else { NOTHING_LEFT })
        .when(running, |blank| {
            blank.child(
                Button::new(ids::SESSION_OPEN_TERMINAL)
                    .ghost()
                    .small()
                    .label("Open the terminal")
                    .on_click(move |_, window, cx| {
                        cockpit.update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
                    }),
            )
        })
        .into_any_element()
}
