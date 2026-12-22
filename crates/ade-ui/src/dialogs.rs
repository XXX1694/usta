use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::dialog::{AlertDialog, Dialog};
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, div};

use crate::theme::layout;
use crate::tokens::{Type, radius, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Usual,
    Destructive,
}

pub fn question(
    alert: AlertDialog,
    title: impl Into<SharedString>,
    note: impl Into<SharedString>,
    answer: &'static str,
    weight: Weight,
    cx: &App,
) -> AlertDialog {
    alert
        .rounded(radius::XL)
        .bg(cx.theme().popover)
        .p(space::S5)
        .width(layout::ALERT_WIDTH)
        .confirm()
        .cancel_variant(ButtonVariant::Ghost)
        .title(title.into())
        .description(note.into())
        .ok_text(answer)
        .ok_variant(match weight {
            Weight::Usual => ButtonVariant::Primary,
            Weight::Destructive => ButtonVariant::Danger,
        })
}

pub fn form(dialog: Dialog, title: &'static str, cx: &App) -> Dialog {
    dialog
        .rounded(radius::XL)
        .bg(cx.theme().popover)
        .p(space::S5)
        .w(layout::DIALOG_WIDTH)
        .close_button(false)
        .title(div().type_title().font_semibold().child(title))
}
