use ade_lsp::Tongue;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, App};

use super::line::{Control, Line};
use crate::choice::menu_of;
use crate::editor::page::leaving;
use crate::ids;
use crate::page::Aside;
use crate::tokens::press;
use crate::words::Words as _;

fn written(tongue: Tongue) -> &'static str {
    match tongue {
        Tongue::Rust => "Rust",
        Tongue::TypeScript => "TypeScript",
        Tongue::Go => "Go",
        Tongue::Swift => "Swift",
        Tongue::Dart => "Dart",
        Tongue::Python => "Python",
    }
}

fn formed(cx: &App) -> Vec<Tongue> {
    let Some(page) = leaving::page(cx) else {
        return Vec::new();
    };
    let page = page.read(cx);
    let all = Tongue::ALL.into_iter();
    all.filter(|tongue| page.is_formed_on_save(*tongue))
        .collect()
}

pub(super) fn on_save(cx: &App) -> Line {
    let formed = formed(cx);
    let told = match formed.as_slice() {
        [] => say::settings::in_no_language().to_owned(),
        some => some
            .iter()
            .map(|tongue| written(*tongue))
            .collect::<Vec<_>>()
            .join(", "),
    };
    let button = Button::new(ids::SETTINGS_FORM_ON_SAVE)
        .label(told.clone())
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .opens(cx);
    let menu = menu_of(
        ids::SETTINGS_FORM_ON_SAVE,
        button,
        Anchor::TopRight,
        move |menu, _, _| {
            Tongue::ALL.into_iter().fold(menu, |menu, tongue| {
                let item = PopupMenuItem::new(written(tongue)).checked(formed.contains(&tongue));
                menu.item(item.on_click(move |_, _, cx| {
                    if let Some(page) = leaving::page(cx) {
                        page.update(cx, |page, cx| page.turns_the_form_of(tongue, cx));
                    }
                }))
            })
        },
    );
    Line::setting(
        say::settings::format_on_save,
        Aside::default(),
        Control::says([told], menu),
        cx,
    )
}
