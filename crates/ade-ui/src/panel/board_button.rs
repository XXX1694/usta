use ade_core::TaskSession;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, Window, px};

use super::Panel;
use crate::ids;
use crate::shortcuts::ShowBoard;
use crate::team::measure::width_of;
use crate::theme::layout;
use crate::tokens::{face, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;

pub(super) fn has_room_for_the_board(
    panel: &Panel,
    session: &TaskSession,
    (can_point, signs): (bool, usize),
    window: &Window,
    cx: &App,
) -> bool {
    let cockpit = panel.cockpit.read(cx);
    let surfaces = cockpit.surfaces_of(session);
    let services = cockpit.has_services(session);
    let services = services.then(say::services::services);
    let count = surfaces.len() + usize::from(services.is_some());
    let words = surfaces.iter().map(|surface| surface.label());
    let words = words.chain(services).chain([say::panel::device_board()]);
    let words = words.chain(can_point.then(say::point::point));
    let words = words.map(|word| {
        let size = face::META.px();
        width_of(word, size, FontWeight::MEDIUM, window, cx)
    });
    let between = space::S6 * count as f32;
    let button = size::ICON.px() + space::S2 + press::PAD.px() * 2.;
    let buttons = button * (signs + 1) as f32;
    let wide = panel.width(window, cx);
    let room = wide - space::S5 * 2. - between - buttons;
    let is_wide = wide >= layout::PANEL_WIDTH;
    is_wide && px(words.sum()) <= room
}

pub(super) fn several_devices(panel: &Panel, is_named: bool, cx: &App) -> Button {
    let cockpit = panel.cockpit.clone();
    Button::new(ids::PREVIEW_BOARD)
        .icon(inline_icon(IconName::Columns3))
        .when(is_named, |button| button.label(say::panel::device_board()))
        .accessibility_label(say::panel::device_board())
        .tooltip_with_action(say::panel::device_board(), &ShowBoard, None)
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_board(cx));
        })
}
