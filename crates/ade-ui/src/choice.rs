use std::rc::Rc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, App, ElementId, IntoElement, SharedString};

use crate::tokens::press;
use crate::words::Words as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hang {
    Start,
    End,
}

impl Hang {
    fn anchor(self) -> Anchor {
        match self {
            Hang::Start => Anchor::TopLeft,
            Hang::End => Anchor::TopRight,
        }
    }
}

pub struct Options<T> {
    current: T,
    shown: SharedString,
    all: Vec<(T, SharedString)>,
    unset: bool,
}

impl<T: Copy + PartialEq> Options<T> {
    pub fn named(current: T, all: &[T], label: impl Fn(T) -> String) -> Self {
        Self {
            current,
            shown: label(current).into(),
            all: all
                .iter()
                .map(|option| (*option, label(*option).into()))
                .collect(),
            unset: false,
        }
    }

    pub fn unset(mut self, unset: bool) -> Self {
        self.unset = unset;
        self
    }

    pub fn known(current: T, all: &[T], label: fn(T) -> &'static str) -> Self {
        Self::named(current, all, |option| label(option).to_owned())
    }
}

pub fn choice<T: Copy + PartialEq + 'static>(
    id: impl Into<ElementId>,
    hang: Hang,
    options: Options<T>,
    pick: impl Fn(T, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let pick = Rc::new(pick);
    let ink = if options.unset {
        cx.theme().muted_foreground
    } else {
        cx.theme().foreground
    };
    Button::new(id)
        .label(options.shown.clone())
        .word(ink, cx)
        .opens(cx)
        .map(|button| match hang {
            Hang::Start => button.ml(-press::PAD),
            Hang::End => button.mr(-press::PAD),
        })
        .dropdown_menu_with_anchor(hang.anchor(), move |menu, _, _| {
            options.all.iter().fold(menu, |menu, (option, label)| {
                let option = *option;
                let pick = Rc::clone(&pick);
                menu.item(
                    PopupMenuItem::new(label.clone())
                        .checked(option == options.current)
                        .on_click(move |_, _, cx| pick(option, cx)),
                )
            })
        })
}
