use ade_words as say;

use crate::widgets::Idle as _;
use ade_core::{Effort, ModelChoice, PermissionMode, SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Selectable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Context, Div, Entity, FontWeight, Hsla, SharedString, Window, div,
};

use super::SessionView;
use super::slash::{self, CLEAR, COMMANDS, Command};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::key_caps::first_keys;
use crate::shortcuts::AddFiles;
use crate::tokens::{Type, press, space};
use crate::widgets::row_icon;
use crate::words::Words as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Room {
    Least,
    Tight,
    Snug,
    Roomy,
}

pub(super) struct Controls<'a> {
    pub view: Entity<SessionView>,
    pub session: &'a TaskSession,
    pub enabled: bool,
    pub blocked: &'static str,
    pub room: Room,
}

impl Controls<'_> {
    pub fn hint(&self, ready: &'static str) -> &'static str {
        if self.enabled { ready } else { self.blocked }
    }

    pub fn set(&self, button: Button, cx: &App) -> Button {
        button
            .word(cx.theme().muted_foreground, cx)
            .font_weight(FontWeight::NORMAL)
            .when(self.room <= Room::Tight, |button| button.px(press::TIGHT))
    }

    pub fn plus(&self, commands: bool, cx: &App) -> AnyElement {
        let view = self.view.clone();
        if !commands {
            return Button::new(ids::COMPOSER_PLUS)
                .map(|button| self.set(button, cx))
                .icon(IconName::Paperclip)
                .idle(cx, !self.enabled)
                .tooltip(self.hint(say::session::add_files_dots()))
                .on_click(move |_, window, cx| {
                    view.update(cx, |view, cx| view.attach(window, cx));
                })
                .into_any_element();
        }
        Button::new(ids::COMPOSER_PLUS)
            .map(|button| self.set(button, cx))
            .icon(IconName::Plus)
            .idle(cx, !self.enabled)
            .tooltip(self.hint(say::session::files_and_commands()))
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                let attach = view.clone();
                let clear = view.clone();
                let mention = PopupMenuItem::element(|window, cx| {
                    let ink = cx.theme().muted_foreground;
                    let keys = first_keys(&AddFiles, window).unwrap_or_default();
                    menu_line(
                        IconName::Paperclip,
                        say::session::add_files_dots(),
                        keys,
                        ink,
                        cx,
                    )
                });
                let clearing = PopupMenuItem::element(|_, cx| {
                    let ink = cx.theme().danger;
                    menu_line(CLEAR.icon, CLEAR.label(), CLEAR.text, ink, cx).text_color(ink)
                });
                let menu = menu
                    .item(mention.on_click(move |_, window, cx| {
                        attach.update(cx, |view, cx| view.attach(window, cx));
                    }))
                    .separator();
                COMMANDS
                    .into_iter()
                    .fold(menu, |menu, command| {
                        let view = view.clone();
                        menu.item(command_item(command).on_click(move |_, _, cx| {
                            view.update(cx, |view, cx| {
                                view.run_command(command.text, cx);
                            });
                        }))
                    })
                    .separator()
                    .item(clearing.danger().on_click(move |_, window, cx| {
                        clear.update(cx, |view, cx| view.confirm_clear(window, cx));
                    }))
            })
            .into_any_element()
    }

    pub fn mode(
        &self,
        modes: Vec<PermissionMode>,
        locked: bool,
        cockpit: Entity<Cockpit>,
        cx: &App,
    ) -> AnyElement {
        let current = self.session.permission_mode;
        let session = self.session.id;
        let button = Button::new(ids::COMPOSER_MODE)
            .map(|button| self.set(button, cx))
            .label(current.label())
            .opens(cx)
            .idle(cx, locked)
            .tooltip(format!(
                "{}: {}",
                say::session::permissions(),
                current.label()
            ))
            .flex_shrink_1()
            .min_w_0();
        button
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                modes.iter().fold(menu, |menu, mode| {
                    let cockpit = cockpit.clone();
                    let mode = *mode;
                    menu.item(
                        PopupMenuItem::new(mode.label())
                            .checked(mode == current)
                            .on_click(move |_, _, cx| {
                                cockpit.update(cx, |cockpit, cx| {
                                    cockpit.switch_mode(session, mode, cx);
                                });
                            }),
                    )
                })
            })
            .into_any_element()
    }

    pub fn model(&self, cx: &App) -> AnyElement {
        let view = self.view.clone();
        let current = self.session.model.as_deref().and_then(ModelChoice::named);
        let label = current.map_or(say::session::model(), ModelChoice::label);
        let button = Button::new(ids::COMPOSER_MODEL)
            .map(|button| self.set(button, cx))
            .label(label)
            .opens(cx)
            .idle(cx, !self.enabled)
            .tooltip(self.hint(say::session::model_command()));
        button
            .dropdown_menu_with_anchor(Anchor::BottomLeft, model_menu(view, current))
            .into_any_element()
    }

    pub fn goal(&self, on: bool, cx: &Context<SessionView>) -> AnyElement {
        let button = Button::new(ids::COMPOSER_GOAL)
            .map(|button| self.set(button, cx))
            .label(say::session::goal())
            .selected(on)
            .idle(cx, !self.enabled)
            .tooltip(self.hint(say::session::work_until_it_is()))
            .on_click(cx.listener(|view, _, window, cx| view.toggle_goal_mode(window, cx)));
        button.into_any_element()
    }
}

pub(super) fn model_menu(
    view: Entity<SessionView>,
    current: Option<ModelChoice>,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    move |menu, _, _| {
        ModelChoice::ALL.into_iter().fold(menu, |menu, model| {
            let view = view.clone();
            menu.item(
                PopupMenuItem::new(model.label())
                    .checked(current == Some(model))
                    .on_click(move |_, _, cx| {
                        view.update(cx, |view, cx| view.pick_model(model, cx));
                    }),
            )
        })
    }
}

fn command_item(command: Command) -> PopupMenuItem {
    PopupMenuItem::element(move |_, cx| command_row(command, cx))
}

pub fn command_row(command: Command, cx: &App) -> Div {
    let ink = cx.theme().muted_foreground;
    menu_line(command.icon, command.label(), command.text, ink, cx)
}

fn menu_line(
    icon: IconName,
    label: &'static str,
    typed: impl Into<SharedString>,
    ink: Hsla,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .gap(space::S2)
        .child(row_icon(icon).text_color(ink))
        .child(div().flex_1().min_w_0().truncate().child(label))
        .child(
            div()
                .pl(space::S4)
                .type_meta()
                .font_family(theme.mono_font_family.clone())
                .text_color(theme.muted_foreground)
                .child(typed.into()),
        )
}

impl SessionView {
    pub fn run_command(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        self.submit(text, cx)
    }

    pub fn pick_effort(&mut self, session: SessionId, effort: Effort, cx: &mut Context<Self>) {
        if self.run_command(&slash::effort_command(effort), cx) {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.keep_effort(session, effort, cx);
            });
        }
    }

    pub fn effort_of(&self, session: SessionId, cx: &App) -> Option<Effort> {
        self.cockpit.read(cx).state().session(session)?.effort
    }

    pub fn confirm_clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let goal = self.shown_goal().is_some();
        let view = cx.entity();
        window.defer(cx, move |window, cx| {
            super::clear::confirm(view, goal, window, cx)
        });
    }
}
