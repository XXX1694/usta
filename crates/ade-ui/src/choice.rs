use std::rc::Rc;

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::popover::{Popover, PopoverState};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, App, Context, DismissEvent, ElementId, Entity, Focusable as _, Hsla, IntoElement,
    SharedString, Window, div, transparent_black,
};

use crate::motion::entering_in;
use crate::tokens::motion::FAST;
use crate::tokens::{press, space};
use crate::widgets::dot;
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
    dots: Vec<Option<Hsla>>,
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
            dots: Vec::new(),
        }
    }

    pub fn dotted(mut self, dot: impl Fn(T) -> Option<Hsla>) -> Self {
        self.dots = self.all.iter().map(|(option, _)| dot(*option)).collect();
        self
    }

    pub fn unset(mut self, unset: bool) -> Self {
        self.unset = unset;
        self
    }

    pub fn shown_as(mut self, shown: impl Into<SharedString>) -> Self {
        self.shown = shown.into();
        self
    }

    pub fn shown(&self) -> SharedString {
        self.shown.clone()
    }

    pub fn known(current: T, all: &[T], label: fn(T) -> &'static str) -> Self {
        Self::named(current, all, |option| label(option).to_owned())
    }
}

fn child(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(id.clone().into(), name.into())
}

fn opened(
    id: &ElementId,
    build: &Rc<impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static>,
    window: &mut Window,
    cx: &mut Context<PopoverState>,
) -> Entity<PopupMenu> {
    let kept = window.use_keyed_state(child(id, "menu"), cx, |_, _| None::<Entity<PopupMenu>>);
    if let Some(menu) = kept.read(cx).clone() {
        return menu;
    }
    let build = Rc::clone(build);
    let menu = PopupMenu::build(window, cx, move |menu, window, cx| build(menu, window, cx));
    kept.update(cx, |kept, _| *kept = Some(menu.clone()));
    menu.focus_handle(cx).focus(window, cx);
    let (popover, kept) = (cx.weak_entity(), kept.downgrade());
    let left = move |_, _: &DismissEvent, window: &mut Window, cx: &mut App| {
        popover
            .update(cx, |popover, cx| popover.dismiss(window, cx))
            .ok();
        kept.update(cx, |kept, _| *kept = None).ok();
    };
    window.subscribe(&menu, cx, left).detach();
    menu
}

pub fn menu_of(
    id: impl Into<ElementId>,
    button: Button,
    anchor: Anchor,
    build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> Popover {
    let id = child(&id.into(), "opens");
    let build = Rc::new(build);
    Popover::new(id.clone())
        .appearance(false)
        .overlay_closable(false)
        .trigger(button)
        .anchor(anchor)
        .content(move |_, window, cx| {
            let menu = opened(&id, &build, window, cx);
            entering_in(FAST, div().child(menu), child(&id, "comes"), cx)
        })
}

fn dotted_item(shade: Option<Hsla>, label: SharedString) -> PopupMenuItem {
    let spoken = label.clone();
    PopupMenuItem::element(move |_, _| {
        let sample = shade.map_or_else(|| dot(transparent_black()), dot);
        h_flex().gap(space::S2).child(sample).child(label.clone())
    })
    .accessibility_label(spoken)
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
    let id = id.into();
    let button = Button::new(id.clone())
        .label(options.shown.clone())
        .word(ink, cx)
        .opens(cx)
        .map(|button| match hang {
            Hang::Start => button.ml(-press::PAD),
            Hang::End => button.mr(-press::PAD),
        });
    menu_of(id, button, hang.anchor(), move |menu, _, _| {
        let all = options.all.iter().enumerate();
        all.fold(menu, |menu, (at, (option, label))| {
            let option = *option;
            let pick = Rc::clone(&pick);
            let item = match options.dots.get(at) {
                Some(shade) => dotted_item(*shade, label.clone()),
                None => PopupMenuItem::new(label.clone()),
            };
            menu.item(
                item.checked(option == options.current)
                    .on_click(move |_, _, cx| pick(option, cx)),
            )
        })
    })
}
