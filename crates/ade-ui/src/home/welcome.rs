use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, TestSupportExt, div};

use crate::cockpit::Cockpit;
use crate::embers::embers;
use crate::shortcuts::AddProject;
use crate::tokens::{Type, size, space, width};
use crate::words::Words as _;
use crate::{ids, projects};

const TITLE: &str = "Add your first project";
const NOTE: &str = "Pick a folder. Usta finds its stack, and Claude Code works in it while you watch every session from here.";
const ADD: &str = "Add project";

pub(super) fn welcome(cockpit: &Entity<Cockpit>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let adder = cockpit.clone();
    v_flex()
        .id(ids::HOME_WELCOME)
        .size_full()
        .items_center()
        .justify_center()
        .p(space::S6)
        .pb(size::HEAD + space::S6)
        .child(embers(size::TILE, theme.primary, None, 0))
        .child(
            div()
                .pt(space::S5)
                .type_heading()
                .font_semibold()
                .child(TITLE),
        )
        .child(
            div()
                .pt(space::S2)
                .pb(space::S6)
                .w_full()
                .max_w(width::TOAST)
                .text_center()
                .text_color(theme.muted_foreground)
                .child(NOTE),
        )
        .child(
            Button::new(ids::HOME_START)
                .label(ADD)
                .commit(false, cx)
                .tooltip_with_action(ADD, &AddProject, None)
                .on_click(move |_, window, cx| {
                    projects::pick(&adder, window, cx, |_, _, _| {});
                }),
        )
        .test_support()
        .into_any_element()
}
