use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, TestSupportExt, div};

use crate::cockpit::Cockpit;
use crate::embers::embers;
use crate::shortcuts::AddProject;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;
use crate::{ids, projects};

const TITLE: &str = "No projects yet";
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
                .pb(space::S6)
                .type_heading()
                .font_semibold()
                .child(TITLE),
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
