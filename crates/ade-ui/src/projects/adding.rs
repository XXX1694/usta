use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::{App, Entity};

use super::pick_to_begin;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::words::Words as _;

pub(crate) fn adds(cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let cockpit = cockpit.clone();
    Button::new(ids::ADD_A_PROJECT)
        .label(say::new_session::add_project())
        .offered(cx.theme().foreground, cx)
        .on_click(move |_, window, cx| pick_to_begin(&cockpit, window, cx))
}
