use ade_core::{PhoneLink, SessionId};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::popover::Popover;
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, AnyElement, App, Entity};

use super::card::{card, clock};
use super::stand::Stand;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::tokens::space;

fn word(stand: &Stand) -> Option<&'static str> {
    match stand {
        Stand::On { .. } => Some(say::phone::on_the_phone()),
        Stand::Lost => Some(say::phone::disconnected()),
        _ => None,
    }
}

fn spoken(stand: &Stand, link: &PhoneLink) -> String {
    match (stand, link) {
        (Stand::On { .. }, PhoneLink::On { heard_at, .. }) => {
            say::phone::spoken_on(clock(*heard_at))
        }
        (Stand::Lost, _) => say::phone::spoken_lost().to_owned(),
        _ => say::phone::spoken_off().to_owned(),
    }
}

pub(crate) fn sign(
    cockpit: &Entity<Cockpit>,
    id: SessionId,
    is_tight: bool,
    cx: &App,
) -> Option<AnyElement> {
    let view = cockpit.read(cx);
    if !view.offers_the_phone(id, cx) {
        return None;
    }
    let stand = view.phone_stand(id)?;
    let link = &view.state().session(id)?.phone.link;
    let word = word(&stand);
    if is_tight && word.is_none() && !link.is_awaited() {
        return None;
    }
    let ink = match stand.is_on() {
        true => cx.theme().foreground,
        false => cx.theme().muted_foreground,
    };
    let button = Button::new(ids::SESSION_PHONE)
        .ghost()
        .text_color(ink)
        .icon(IconName::Smartphone)
        .accessibility_label(spoken(&stand, link))
        .tooltip(say::phone::title())
        .when_some(word.filter(|_| !is_tight), |button, word| {
            button.label(word)
        });
    let (looks, shown) = (cockpit.clone(), cockpit.clone());
    Some(
        Popover::new(ids::PHONE_POPOVER)
            .anchor(Anchor::TopRight)
            .offset(space::S2)
            .on_open_change(move |is_open, _, cx| {
                if *is_open {
                    looks.update(cx, |cockpit, cx| cockpit.looks_beside_the_phone(cx));
                }
            })
            .trigger(button)
            .content(move |_, window, cx| card(&shown, id, window, cx))
            .into_any_element(),
    )
}
