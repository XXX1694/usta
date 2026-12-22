use std::rc::Rc;

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::{App, IntoElement};

pub fn choice<T: Copy + PartialEq + 'static>(
    id: &'static str,
    current: T,
    options: &'static [T],
    label: fn(T) -> &'static str,
    pick: impl Fn(T, &mut App) + 'static,
) -> impl IntoElement {
    let pick = Rc::new(pick);
    Button::new(id)
        .outline()
        .label(label(current))
        .dropdown_caret(true)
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
