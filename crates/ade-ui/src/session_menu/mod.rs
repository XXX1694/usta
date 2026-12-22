mod dialogs;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, App, Context, Div, Entity, MouseButton, Window};

use crate::cockpit::Cockpit;
use crate::ids;

const RENAME: &str = "Rename…";
const PIN: &str = "Pin";
const UNPIN: &str = "Unpin";
const END: &str = "End session";
const RESUME: &str = "Resume";
const ARCHIVE: &str = "Archive";
const UNARCHIVE: &str = "Unarchive";
const DELETE: &str = "Delete…";
const MORE: &str = "Session actions";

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
                .tooltip(MORE)
                .dropdown_menu_with_anchor(Anchor::TopRight, menu(cockpit, id)),
        )
}

fn items(
    menu: PopupMenu,
    cockpit: &Entity<Cockpit>,
    id: ade_core::SessionId,
    cx: &App,
) -> PopupMenu {
    let view = cockpit.read(cx);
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
    let menu = menu.item(entry(RENAME, cockpit, move |cockpit, window, cx| {
        dialogs::rename(&cockpit, id, window, cx);
    }));
    let menu = if archived {
        menu
    } else {
        menu.item(entry(
            if pinned { UNPIN } else { PIN },
            cockpit,
            move |cockpit, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.toggle_pin(id, cx));
            },
        ))
    };
    if running {
        return menu
            .separator()
            .item(entry(END, cockpit, move |cockpit, window, cx| {
                dialogs::end(&cockpit, id, window, cx);
            }));
    }
    menu.separator()
        .item(
            entry(RESUME, cockpit, move |cockpit, window, cx| {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.resume_earlier(id, window, cx);
                });
            })
            .disabled(!resumable),
        )
        .item(entry(
            if archived { UNARCHIVE } else { ARCHIVE },
            cockpit,
            move |cockpit, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.archive_session(id, !archived, cx));
            },
        ))
        .separator()
        .item(
            entry(DELETE, cockpit, move |cockpit, window, cx| {
                dialogs::delete(&cockpit, id, window, cx);
            })
            .danger(),
        )
}

fn entry(
    label: &'static str,
    cockpit: &Entity<Cockpit>,
    run: impl Fn(Entity<Cockpit>, &mut Window, &mut App) + 'static,
) -> PopupMenuItem {
    let cockpit = cockpit.clone();
    PopupMenuItem::new(label).on_click(move |_, window, cx| run(cockpit.clone(), window, cx))
}
