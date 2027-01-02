use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Entity, SharedString, TestSupportExt, div};

use super::Panel;
use super::new_tab::new_tab;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::terminals::{Preset, TabId, TerminalTab, Terminals};
use crate::theme::layout;
use crate::tokens::{Type, press, size, space, width};
use crate::widgets::empty_state;
use crate::words::Words as _;

pub(super) fn terminal(
    panel: &Panel,
    session: &Arc<TaskSession>,
    cx: &Context<Panel>,
) -> AnyElement {
    let cockpit = panel.cockpit.clone();
    let terminals = cockpit.read(cx).terminals().clone();
    let dock = terminals.read(cx);
    let tabs = dock.laid_out(session.id);
    let active = dock.active(session.id);
    let stripped = !tabs.is_empty() || cockpit.read(cx).terminal_maximized();
    v_flex()
        .size_full()
        .when(stripped, |panel| {
            panel.child(strip(&cockpit, &terminals, session, &tabs, active, cx))
        })
        .child(match active {
            Some(tab) => match tab.view.read(cx).told_failure() {
                Some(why) => failed(&terminals, session, tab, why, cx),
                None => div()
                    .flex_1()
                    .min_h_0()
                    .child(tab.view.clone())
                    .into_any_element(),
            },
            None => empty(&terminals, session, cx),
        })
        .children(active.and_then(|tab| ended(&terminals, session, tab, cx)))
        .into_any_element()
}

fn strip(
    cockpit: &Entity<Cockpit>,
    terminals: &Entity<Terminals>,
    session: &Arc<TaskSession>,
    tabs: &[&TerminalTab],
    active: Option<&TerminalTab>,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let maximized = cockpit.read(cx).terminal_maximized();
    let toggle = cockpit.clone();
    h_flex()
        .id(ids::TERMINAL_TABS)
        .flex_none()
        .w_full()
        .min_w_0()
        .h(size::ROW_LG)
        .pl(space::S5)
        .pr(space::S3)
        .gap(space::S5)
        .border_b_1()
        .border_color(theme.border)
        .children(tabs.iter().map(|tab| {
            let shown = active.is_some_and(|active| active.id == tab.id);
            terminal_tab(terminals, session.id, tab, shown, cx)
        }))
        .child(
            h_flex()
                .flex_1()
                .h_full()
                .ml(-space::S2)
                .justify_between()
                .child(new_tab(cockpit, terminals, session, cx))
                .child(
                    Button::new(ids::TERMINAL_MAXIMIZE)
                        .ghost()
                        .text_color(theme.muted_foreground)
                        .icon(if maximized {
                            IconName::Minimize2
                        } else {
                            IconName::Maximize2
                        })
                        .tooltip(if maximized {
                            say::panel::restore()
                        } else {
                            say::panel::maximize()
                        })
                        .on_click(move |_, _, cx| {
                            toggle.update(cx, |cockpit, cx| {
                                cockpit.toggle_terminal_maximized(cx);
                            });
                        }),
                ),
        )
        .test_support()
        .into_any_element()
}

fn terminal_tab(
    terminals: &Entity<Terminals>,
    session: SessionId,
    tab: &TerminalTab,
    active: bool,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let id = tab.id;
    let view = tab.view.read(cx);
    let ended = view.has_ended();
    let is_told_below = active && view.failure().is_some();
    let closes = !tab.agent || ended;
    let select = terminals.clone();
    let bright = theme.foreground;
    h_flex()
        .id(ids::terminal_tab(id.value()))
        .relative()
        .min_w_0()
        .h_full()
        .gap(space::S1)
        .type_meta()
        .cursor_pointer()
        .text_color(theme.muted_foreground)
        .hover(move |tab| tab.text_color(bright))
        .when(active, |tab| {
            tab.text_color(bright).font_semibold().child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(space::ICON_EDGE)
                    .h(layout::HAIRLINE)
                    .bg(bright),
            )
        })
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
        .children((ended && !is_told_below).then(|| ending(tab, cx)))
        .children(closes.then(|| close_button(terminals, session, id, cx)))
        .test_support()
        .into_any_element()
}

fn ending(tab: &TerminalTab, cx: &App) -> Div {
    let theme = cx.theme();
    let (word, tone) = match tab.view.read(cx).failure() {
        Some(_) => (say::panel::tab_failed(), theme.danger),
        None => (say::panel::tab_ended(), theme.muted_foreground),
    };
    div()
        .flex_none()
        .type_caption()
        .font_normal()
        .text_color(tone)
        .child(word)
}

fn close_button(terminals: &Entity<Terminals>, session: SessionId, tab: TabId, cx: &App) -> Button {
    let close = terminals.clone();
    Button::new(ids::terminal_close(tab.value()))
        .ghost()
        .xsmall()
        .flex_none()
        .icon(IconName::X)
        .text_color(cx.theme().muted_foreground)
        .tooltip(say::common::close())
        .on_click(move |_, _, cx| {
            close.update(cx, |terminals, cx| terminals.close(session, tab, cx));
        })
}

fn empty(terminals: &Entity<Terminals>, session: &Arc<TaskSession>, cx: &App) -> AnyElement {
    let terminals = terminals.clone();
    let session = Arc::clone(session);
    let open = Button::new(ids::TERMINAL_OPEN_SHELL)
        .label(say::panel::open_shell())
        .word(cx.theme().foreground, cx)
        .on_click(move |_, window, cx| {
            terminals.update(cx, |terminals, cx| {
                terminals.open_preset(&session, Preset::Shell, window, cx);
            });
        });
    div()
        .flex_1()
        .min_h_0()
        .child(empty_state(
            say::panel::no_terminal_open(),
            Some(open.into_any_element()),
            cx,
        ))
        .into_any_element()
}

fn ended(
    terminals: &Entity<Terminals>,
    session: &Arc<TaskSession>,
    tab: &TerminalTab,
    cx: &App,
) -> Option<AnyElement> {
    let view = tab.view.read(cx);
    let exit = view.exit()?;
    let theme = cx.theme();
    let text = match exit {
        _ if tab.is_a_server() => say::servers::connection_closed().to_owned(),
        Some(code) if code != 0 => say::panel::exited_with_code(&tab.name, code),
        _ => say::panel::exited(&tab.name),
    };
    Some(
        h_flex()
            .id(ids::TERMINAL_ENDED)
            .flex_none()
            .h(size::ROW_XL)
            .pl(space::S5)
            .pr(space::S5 - press::PAD)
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
            .children(again(terminals, session, tab, cx))
            .test_support()
            .into_any_element(),
    )
}

fn again(
    terminals: &Entity<Terminals>,
    session: &Arc<TaskSession>,
    tab: &TerminalTab,
    cx: &App,
) -> Option<Button> {
    let (terminals, session, id) = (terminals.clone(), Arc::clone(session), tab.id);
    let label = match tab.is_a_server() {
        true => say::servers::connect_again(),
        false => say::panel::restart(),
    };
    (!tab.is_a_log()).then(|| {
        Button::new(ids::TERMINAL_RESTART)
            .label(label)
            .word(cx.theme().foreground, cx)
            .on_click(move |_, window, cx| {
                terminals.update(cx, |terminals, cx| {
                    terminals.start_again(&session, id, window, cx);
                    terminals.focus_active(session.id, window, cx);
                });
            })
    })
}

fn failed(
    terminals: &Entity<Terminals>,
    session: &Arc<TaskSession>,
    tab: &TerminalTab,
    why: String,
    cx: &App,
) -> AnyElement {
    let again = again(terminals, session, tab, cx).map(IntoElement::into_any_element);
    div()
        .id(ids::TERMINAL_ENDED)
        .flex_1()
        .min_h_0()
        .child(empty_state(why, again, cx))
        .test_support()
        .into_any_element()
}
