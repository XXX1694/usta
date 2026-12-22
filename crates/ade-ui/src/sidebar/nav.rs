use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    Action, AnyElement, App, Context, Div, Focusable as _, Role, Stateful, TestSupportExt, Window,
    div,
};

use super::Sidebar;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::shortcuts::SearchSessions;
use crate::surface::list_row;
use crate::tokens::{Type, inner_ring, size, space};
use crate::widgets::{ROW_GROUP, glyph};

pub(super) fn nav_row(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    selected: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let bright = cx.theme().foreground;
    list_row(id, selected, window, cx)
        .group(ROW_GROUP)
        .role(Role::Button)
        .aria_label(label)
        .keyboard_stop(cx)
        .type_body()
        .text_color(if selected {
            cx.theme().foreground
        } else {
            cx.theme().muted_foreground
        })
        .when(selected, |row| row.font_semibold())
        .hover(|row| row.text_color(bright))
        .child(glyph(icon, size::ICON, selected, cx))
        .child(div().flex_1().min_w_0().truncate().child(label))
}

pub(super) fn hint(action: &dyn Action, window: &Window, cx: &App) -> Option<Div> {
    let lit = fill::idle_lit(cx);
    Kbd::binding_for_action(action, None, window).map(|keys| {
        div()
            .flex_none()
            .type_caption()
            .text_color(fill::idle(cx))
            .group_hover(ROW_GROUP, move |hint| hint.text_color(lit))
            .child(keys.appearance(false))
    })
}

impl Sidebar {
    pub(super) fn search_row(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let search = self.search.read(cx);
        let focused = search.focus_handle(cx).is_focused(window);
        let written = !search.value().is_empty();
        let keys = (!focused && !written)
            .then(|| hint(&SearchSessions, window, cx))
            .flatten();
        list_row(ids::SIDEBAR_SEARCH, false, window, cx)
            .cursor_text()
            .group(ROW_GROUP)
            .when(focused, |row| row.shadow(inner_ring(fill::ring(cx))))
            .on_click(cx.listener(|this, _, window, cx| this.focus_search(window, cx)))
            .child(glyph(IconName::Search, size::ICON, focused, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(written, |field| field.mr(-space::S2))
                    .child(
                        Input::new(&self.search)
                            .appearance(false)
                            .cleanable(true)
                            .type_body()
                            .p_0(),
                    ),
            )
            .children(keys)
            .test_support()
            .into_any_element()
    }
}
