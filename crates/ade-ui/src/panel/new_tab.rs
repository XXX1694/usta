use std::sync::Arc;

use ade_core::TaskSession;
use ade_services::{Server, Servers};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, SharedString, div};

use crate::cockpit::Cockpit;
use crate::command_palette;
use crate::ids;
use crate::terminals::{Preset, Terminals};
use crate::tokens::{Type, space, width};

const MOST_SERVERS: usize = 8;
const SOUGHT: &str = "ssh";

pub(super) fn new_tab(
    cockpit: &Entity<Cockpit>,
    terminals: &Entity<Terminals>,
    session: &Arc<TaskSession>,
    cx: &App,
) -> impl IntoElement + use<> {
    let (cockpit, terminals) = (cockpit.clone(), terminals.clone());
    let session = Arc::clone(session);
    Button::new(ids::TERMINAL_NEW)
        .ghost()
        .icon(IconName::Plus)
        .text_color(cx.theme().muted_foreground)
        .tooltip(say::panel::new_terminal())
        .dropdown_menu(move |menu, _, cx| {
            let menu = Preset::ALL.into_iter().fold(menu, |menu, preset| {
                let terminals = terminals.clone();
                let session = Arc::clone(&session);
                menu.item(
                    PopupMenuItem::new(preset.label()).on_click(move |_, window, cx| {
                        terminals.update(cx, |terminals, cx| {
                            terminals.open_preset(&session, preset, window, cx);
                        });
                    }),
                )
            });
            let known = Arc::clone(cockpit.read(cx).servers_known());
            cockpit.update(cx, |cockpit, cx| cockpit.look_for_servers(cx));
            with_servers(menu, &known, &cockpit)
        })
}

pub(crate) fn told_of(server: &Server) -> String {
    match server.depends_on_conditions {
        true => say::servers::may_change().to_owned(),
        false => server.place(),
    }
}

fn entry(server: &Server, cockpit: &Entity<Cockpit>) -> PopupMenuItem {
    let name = SharedString::from(server.name.clone());
    let aside = SharedString::from(told_of(server));
    let spoken = SharedString::from(format!("{name}, {aside}"));
    let (cockpit, opened) = (cockpit.clone(), server.name.clone());
    PopupMenuItem::element(move |_, cx| {
        h_flex()
            .w_full()
            .gap(space::S5)
            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
            .child(
                div()
                    .flex_none()
                    .max_w(width::FIELD)
                    .truncate()
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .child(aside.clone()),
            )
    })
    .accessibility_label(spoken)
    .on_click(move |_, window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.open_a_server(&opened, window, cx));
    })
}

fn with_servers(menu: PopupMenu, known: &Servers, cockpit: &Entity<Cockpit>) -> PopupMenu {
    if *known == Servers::default() {
        return menu;
    }
    let menu = menu.separator().label(say::servers::servers());
    let shown = known.servers.iter().take(MOST_SERVERS);
    let menu = shown.fold(menu, |menu, server| menu.item(entry(server, cockpit)));
    let menu = match known.servers.len() > MOST_SERVERS {
        true => {
            let cockpit = cockpit.clone();
            let all = PopupMenuItem::new(say::servers::all_servers());
            menu.item(all.on_click(move |_, window, cx| {
                command_palette::open_asking(&cockpit, SOUGHT.to_owned(), window, cx);
            }))
        }
        false => menu,
    };
    match known.unread {
        0 => menu,
        count => menu.label(say::servers::files_not_read(count)),
    }
}
