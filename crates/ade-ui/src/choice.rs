use std::rc::Rc;

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{App, IntoElement, div};

use crate::tokens::{Type, width};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Column,
    Lane,
}

pub fn choice<T: Copy + PartialEq + 'static>(
    id: &'static str,
    fit: Fit,
    current: T,
    options: &'static [T],
    label: fn(T) -> &'static str,
    pick: impl Fn(T, &mut App) + 'static,
) -> impl IntoElement {
    let pick = Rc::new(pick);
    Button::new(id)
        .outline()
        .accessibility_label(label(current))
        .child(div().type_meta().child(label(current)))
        .dropdown_caret(true)
        .map(|button| match fit {
            Fit::Column => button.w(width::CHOICE),
            Fit::Lane => button.w_full(),
        })
        .dropdown_menu(move |menu, _, _| {
            options.iter().fold(menu, |menu, option| {
                let option = *option;
                let pick = Rc::clone(&pick);
                menu.item(
                    PopupMenuItem::new(label(option))
                        .checked(option == current)
                        .on_click(move |_, _, cx| pick(option, cx)),
                )
            })
        })
}
