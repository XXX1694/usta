mod dialogs;

use ade_core::{TaskSession, VariantGroup};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, App, Context, Div, Entity, MouseButton, Window};

use crate::address::{Address, Place};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::transcript;
use crate::variants::asks_to_take_none;

pub use dialogs::what_stays;
pub(crate) use dialogs::{end_after_a_question, end_and_put_away};

pub fn menu(
    cockpit: &Entity<Cockpit>,
    id: ade_core::SessionId,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    let cockpit = cockpit.clone();
    move |menu, _, cx| items(menu, &cockpit, id, cx)
}

pub fn more(cockpit: &Entity<Cockpit>, id: ade_core::SessionId, place: &'static str) -> Div {
    h_flex()
        .flex_none()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            Button::new(ids::session_more(place, id))
                .ghost()
                .xsmall()
                .icon(IconName::Ellipsis)
                .tooltip(say::session_menu::session_actions())
                .dropdown_menu_with_anchor(Anchor::TopRight, menu(cockpit, id)),
        )
}

fn of_the_variants(menu: PopupMenu, cockpit: &Entity<Cockpit>, group: &VariantGroup) -> PopupMenu {
    let (id, all) = (group.id, group.variants.len());
    menu.item(entry(
        say::variants::compare(),
        cockpit,
        move |cockpit, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.open_variants(id, cx));
        },
    ))
    .separator()
    .item(entry(
        say::variants::take_none(),
        cockpit,
        move |cockpit, window, cx| {
            asks_to_take_none(&cockpit, id, all, window, cx);
        },
    ))
}

fn items(
    menu: PopupMenu,
    cockpit: &Entity<Cockpit>,
    id: ade_core::SessionId,
    cx: &App,
) -> PopupMenu {
    let view = cockpit.read(cx);
    if let Some(group) = view.state().ways().open_one(id) {
        return of_the_variants(menu, cockpit, group);
    }
    let Some(session) = view.known_session(id) else {
        return menu;
    };
    let running = view.is_running(id, cx);
    let archived = session.archived;
    let pinned = view.is_pinned(id);
    let resumable = view.state().session(id).map_or_else(
        || session.agent_session.is_some(),
        |_| view.can_resume(id, cx),
    );
    let menu = menu.item(entry(
        say::session_menu::rename(),
        cockpit,
        move |cockpit, window, cx| {
            dialogs::rename(&cockpit, id, window, cx);
        },
    ));
    let menu = if archived {
        menu
    } else {
        menu.item(entry(
            if pinned {
                say::session_menu::unpin()
            } else {
                say::session_menu::pin()
            },
            cockpit,
            move |cockpit, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.toggle_pin(id, cx));
            },
        ))
    };
    let to_the_phone = view.offers_the_phone(id, cx) && !view.is_on_the_phone(id);
    let menu = match to_the_phone {
        false => menu,
        true => menu.item(entry(
            say::phone::send(),
            cockpit,
            move |cockpit, window, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.sends_to_the_phone(id, window, cx));
            },
        )),
    };
    let has_an_open_one = view.selected_session().is_some();
    let menu = match has_an_open_one && !archived && !view.has_a_column(id) {
        false => menu,
        true => menu.item(entry(
            say::columns::open_beside(),
            cockpit,
            move |cockpit, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.open_beside(id, cx));
            },
        )),
    };
    let menu = of_the_talk(menu, cockpit, &session);
    let menu = of_the_links(menu, cockpit, id, cx);
    if running {
        return menu.separator().item(entry(
            say::commands::end_session(),
            cockpit,
            move |cockpit, window, cx| {
                dialogs::end(&cockpit, id, window, cx);
            },
        ));
    }
    menu.separator()
        .item(
            entry(
                say::session_menu::resume(),
                cockpit,
                move |cockpit, window, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.resume_earlier(id, window, cx);
                    });
                },
            )
            .disabled(!resumable),
        )
        .item(entry(
            match archived {
                true => say::session_menu::unarchive(),
                false => say::session_menu::archive(),
            },
            cockpit,
            move |cockpit, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.archive_session(id, !archived, cx));
            },
        ))
        .separator()
        .item(
            entry(
                say::session_menu::delete(),
                cockpit,
                move |cockpit, window, cx| {
                    dialogs::delete(&cockpit, id, window, cx);
                },
            )
            .danger(),
        )
}

fn of_the_talk(menu: PopupMenu, cockpit: &Entity<Cockpit>, session: &TaskSession) -> PopupMenu {
    let menu = menu.separator();
    if !session.talks_in_the_chat() {
        return menu;
    }
    let id = session.id;
    menu.item(entry(
        say::session_menu::copy_the_talk(),
        cockpit,
        move |cockpit, window, cx| transcript::copy(&cockpit, id, window, cx),
    ))
    .item(entry(
        say::session_menu::save_the_talk(),
        cockpit,
        move |cockpit, window, cx| transcript::save(&cockpit, id, window, cx),
    ))
}

fn of_the_links(
    menu: PopupMenu,
    cockpit: &Entity<Cockpit>,
    id: ade_core::SessionId,
    cx: &App,
) -> PopupMenu {
    let view = cockpit.read(cx);
    let whole = Address {
        session: id,
        place: Place::Session,
    };
    let links = [
        (say::links::copy(), Some(whole)),
        (
            say::links::copy_the_question(),
            view.address_of_the_question(id),
        ),
        (say::links::copy_the_pr(), view.address_of_the_pr(id)),
    ];
    let links = links
        .into_iter()
        .filter_map(|(label, address)| Some((label, address?)));
    links.fold(menu, |menu, (label, address)| {
        menu.item(entry(label, cockpit, move |_, window, cx| {
            address.copy(window, cx);
        }))
    })
}

fn entry(
    label: &'static str,
    cockpit: &Entity<Cockpit>,
    run: impl Fn(Entity<Cockpit>, &mut Window, &mut App) + 'static,
) -> PopupMenuItem {
    let cockpit = cockpit.clone();
    PopupMenuItem::new(label).on_click(move |_, window, cx| run(cockpit.clone(), window, cx))
}
