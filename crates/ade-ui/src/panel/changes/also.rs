use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, Role, SharedString, TestSupportExt, div};

use crate::cockpit::Cockpit;
use crate::widgets::inline_icon;

pub(super) fn also(
    cockpit: &Cockpit,
    session: SessionId,
    (id, path): (ElementId, &str),
    cx: &App,
) -> Option<impl IntoElement + use<>> {
    let (other, places) = cockpit.also_changes(session, path)?;
    let title = other.shown_title();
    let told = SharedString::from(match places {
        0 => say::collide::edits_it_too(title),
        places => say::collide::collides_here(title, places as usize),
    });
    let sign = inline_icon(IconName::UsersRound).text_color(cx.theme().muted_foreground);
    let sign = div()
        .id(id)
        .flex_none()
        .role(Role::Image)
        .aria_label(told.clone())
        .tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
        .child(sign)
        .test_support();
    Some(sign)
}
