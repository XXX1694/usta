use ade_services::{Act, Service};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, ClipboardItem, Context, Div, MouseButton, WeakEntity, Window};

use super::{ServicesView, told};
use crate::ids;

type Built = Box<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu>;

fn entry(label: &'static str, act: Act, view: &WeakEntity<ServicesView>) -> PopupMenuItem {
    let view = view.clone();
    PopupMenuItem::new(label).on_click(move |_, window, cx| {
        let act = act.clone();
        let _ = view.update(cx, |view, cx| view.asks_or_acts(act, window, cx));
    })
}

pub(super) fn has_one(service: &Service) -> bool {
    service.is_made && (service.condition.is_up() || !service.ports.is_empty())
}

pub(super) fn menu(service: &Service, view: WeakEntity<ServicesView>) -> Built {
    let service = service.clone();
    Box::new(move |menu, _, _| {
        let act = |label, act: fn(Service) -> Act| entry(label, act(service.clone()), &view);
        let menu = match service.condition.is_up() {
            true => menu
                .item(act(say::services::stop(), Act::Stop))
                .item(act(say::services::restart(), Act::Restart))
                .item(act(say::services::shell(), Act::Shell)),
            false => menu,
        };
        let Some(address) = service.ports.first().map(|port| port.address()) else {
            return menu;
        };
        let copy = PopupMenuItem::new(say::services::copy_address());
        menu.item(copy.on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(address.clone()));
        }))
    })
}

pub(super) fn more(service: &Service, view: WeakEntity<ServicesView>) -> Div {
    h_flex()
        .flex_none()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            Button::new(ids::service_more(&told::name(service)))
                .ghost()
                .xsmall()
                .icon(IconName::Ellipsis)
                .tooltip(say::services::more_about_it())
                .dropdown_menu_with_anchor(Anchor::TopRight, menu(service, view)),
        )
}
