use std::rc::Rc;

use ade_core::ProjectId;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, Window, div};

use super::for_a;
use crate::ids;
use crate::tokens::{press, width};
use crate::words::Words as _;

pub(crate) fn choose(
    project: Option<ProjectId>,
    picks: impl Fn(&str, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Option<AnyElement> {
    if for_a(project, cx).is_empty() {
        return None;
    }
    let picks = Rc::new(picks);
    let button = Button::new(ids::SAVED_PROMPTS_CHOICE)
        .label(say::saved::saved_requests())
        .word(cx.theme().muted_foreground, cx)
        .ml(-press::PAD)
        .opens(cx)
        .dropdown_menu(move |menu, _, cx| {
            let menu = menu.scrollable(true).max_w(width::LANE);
            for_a(project, cx).into_iter().fold(menu, |menu, prompt| {
                let picks = Rc::clone(&picks);
                let title = SharedString::from(prompt.title().to_owned());
                let item = PopupMenuItem::element(move |_, _| {
                    div().w_full().min_w_0().truncate().child(title.clone())
                });
                menu.item(item.on_click(move |_, window, cx| picks(&prompt.text, window, cx)))
            })
        });
    Some(button.into_any_element())
}
