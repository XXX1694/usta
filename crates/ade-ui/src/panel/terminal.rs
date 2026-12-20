use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, TestSupportExt, div};

use super::Panel;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::terminals::{Preset, TerminalTab, Terminals};
use crate::tokens::{Type, radius, size, space, width};

const NO_TERMINAL: &str = "No terminal is open for this session.";

pub(super) fn terminal(
    panel: &Panel,
    session: &Arc<TaskSession>,
    cx: &Context<Panel>,
) -> AnyElement {
    let cockpit = panel.cockpit.clone();
    let terminals = cockpit.read(cx).terminals().clone();
    let dock = terminals.read(cx);
    let tabs = dock.tabs(session.id);
    let active = dock.active(session.id);
    v_flex()
        .size_full()
        .child(strip(&cockpit, &terminals, session, tabs, active, cx))
        .child(match active {
            Some(tab) => div()
                .flex_1()
                .min_h_0()
                .child(tab.view.clone())
                .into_any_element(),
            None => empty(&terminals, session, cx),
        })
        .children(active.and_then(|tab| ended(&terminals, session.id, tab, cx)))
        .into_any_element()
}

fn strip(
    cockpit: &Entity<Cockpit>,
    terminals: &Entity<Terminals>,
    session: &Arc<TaskSession>,
    tabs: &[TerminalTab],
    active: Option<&TerminalTab>,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let maximized = cockpit.read(cx).terminal_maximized();
    let toggle = cockpit.clone();
    h_flex()
        .id(ids::TERMINAL_TABS)
        .flex_none()
        .min_w_0()
        .h(size::ROW_XL)
        .px(space::S2)
        .gap(space::S0_5)
        .border_b_1()
        .border_color(theme.border)
        .children(tabs.iter().map(|tab| {
            chip(
                terminals,
                session.id,
                tab,
                active.is_some_and(|active| active.id == tab.id),
                cx,
            )
        }))
        .child(new_tab(terminals, session))
        .child(div().flex_1())
        .child(
            Button::new(ids::TERMINAL_MAXIMIZE)
                .ghost()
                .icon(if maximized {
                    IconName::Minimize2
                } else {
                    IconName::Maximize2
                })
                .tooltip(if maximized {
                    "Restore the chat"
                } else {
                    "Maximize the terminal"
                })
                .on_click(move |_, _, cx| {
                    toggle.update(cx, |cockpit, cx| cockpit.toggle_terminal_maximized(cx));
                }),
        )
        .test_support()
        .into_any_element()
}

fn chip(
    terminals: &Entity<Terminals>,
    session: SessionId,
    tab: &TerminalTab,
    active: bool,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let id = tab.id;
    let ended = tab.view.read(cx).has_ended();
    let select = terminals.clone();
    let close = terminals.clone();
    let (hover, chosen) = (fill::hover(cx), fill::selected(cx));
    h_flex()
        .id(ids::terminal_tab(id.value()))
        .min_w_0()
        .h(size::ROW_SM)
        .pl(space::S2)
        .pr(space::S1)
        .gap(space::S1)
        .rounded(radius::MD)
        .type_meta()
        .cursor_pointer()
        .text_color(if active {
            theme.foreground
        } else {
            theme.muted_foreground
        })
        .when(active, |chip| chip.bg(chosen))
        .hover(move |style| style.bg(hover))
        .on_click(move |_, window, cx| {
            select.update(cx, |terminals, cx| {
                terminals.select(session, id, cx);
                terminals.focus_active(session, window, cx);
            });
        })
        .child(
            div()
                .min_w_0()
                .max_w(width::FIELD)
                .truncate()
                .child(SharedString::from(tab.name.clone())),
        )
        .when(ended, |chip| {
            chip.child(div().text_color(theme.muted_foreground).child(
                if tab.view.read(cx).failure().is_some() {
                    "failed"
                } else {
                    "ended"
                },
            ))
        })
        .when(!tab.agent || ended, |chip| {
            chip.child(
                Button::new(ids::terminal_close(id.value()))
                    .ghost()
                    .xsmall()
                    .icon(IconName::X)
                    .tooltip("Close the tab")
                    .on_click(move |_, _, cx| {
                        close.update(cx, |terminals, cx| terminals.close(session, id, cx));
                    }),
            )
        })
        .when(tab.agent && !ended, |chip| chip.pr(space::S2))
        .test_support()
        .into_any_element()
}

fn new_tab(terminals: &Entity<Terminals>, session: &Arc<TaskSession>) -> impl IntoElement {
    let terminals = terminals.clone();
    let session = Arc::clone(session);
    Button::new(ids::TERMINAL_NEW)
        .ghost()
        .icon(IconName::Plus)
        .tooltip("New terminal tab")
        .dropdown_menu(move |menu, _, _| {
            Preset::ALL.into_iter().fold(menu, |menu, preset| {
                let terminals = terminals.clone();
                let session = Arc::clone(&session);
                menu.item(
                    PopupMenuItem::new(preset.label()).on_click(move |_, window, cx| {
                        terminals.update(cx, |terminals, cx| {
                            terminals.open_preset(
                                session.id,
                                &session.project_root,
                                preset,
                                window,
                                cx,
                            );
                        });
                    }),
                )
            })
        })
}

fn empty(terminals: &Entity<Terminals>, session: &Arc<TaskSession>, cx: &App) -> AnyElement {
    let terminals = terminals.clone();
    let session = Arc::clone(session);
    v_flex()
        .flex_1()
        .min_h_0()
        .items_center()
        .justify_center()
        .gap(space::S3)
        .text_color(cx.theme().muted_foreground)
        .child(NO_TERMINAL)
        .child(
            Button::new(ids::TERMINAL_OPEN_SHELL)
                .outline()
                .label("Open a shell")
                .on_click(move |_, window, cx| {
                    terminals.update(cx, |terminals, cx| {
                        terminals.open_preset(
                            session.id,
                            &session.project_root,
                            Preset::Shell,
                            window,
                            cx,
                        );
                    });
                }),
        )
        .into_any_element()
}

fn ended(
    terminals: &Entity<Terminals>,
    session: SessionId,
    tab: &TerminalTab,
    cx: &App,
) -> Option<AnyElement> {
    let view = tab.view.read(cx);
    if !view.has_ended() {
        return None;
    }
    let theme = cx.theme();
    let text = match view.exit() {
        Some(Some(code)) if code != 0 => format!("{} exited with code {code}.", tab.name),
        Some(_) => format!("{} exited.", tab.name),
        None => format!("{} did not start.", tab.name),
    };
    let terminals = terminals.clone();
    let id = tab.id;
    Some(
        h_flex()
            .id(ids::TERMINAL_ENDED)
            .flex_none()
            .h(size::ROW_XL)
            .px(space::S3)
            .gap(space::S3)
            .border_t_1()
            .border_color(theme.border)
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(text)),
            )
            .child(
                Button::new(ids::TERMINAL_RESTART)
                    .ghost()
                    .label("Start again")
                    .on_click(move |_, window, cx| {
                        terminals.update(cx, |terminals, cx| {
                            terminals.restart(session, id, window, cx);
                            terminals.focus_active(session, window, cx);
                        });
                    }),
            )
            .test_support()
            .into_any_element(),
    )
}
