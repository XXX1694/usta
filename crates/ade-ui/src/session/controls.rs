use crate::widgets::Idle as _;
use ade_core::{Effort, ModelChoice, PermissionMode, SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Selectable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, Window, div};

use super::SessionView;
use super::slash::{self, CLEAR, COMMANDS, Command};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::tokens::{Type, space};
use crate::widgets::row_icon;

const MODEL_LABEL: &str = "Model";
const MODEL_HINT: &str = "Switch the model: /model";
const PLUS_HINT: &str = "Mention files and run Claude Code commands";
const MENTION_LABEL: &str = "Mention files…";
const COMMANDS_LABEL: &str = "Commands";
const GOAL_LABEL: &str = "Goal";
const GOAL_HINT: &str = "Work until it is done: /goal";
const MODE_HINT: &str = "Permission mode";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Room {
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

    pub fn plus(&self, commands: bool, cx: &App) -> AnyElement {
        let view = self.view.clone();
        if !commands {
            return Button::new(ids::COMPOSER_PLUS)
                .ghost()
                .icon(IconName::Paperclip)
                .idle(cx, !self.enabled)
                .tooltip(self.hint(MENTION_LABEL))
                .on_click(move |_, window, cx| {
                    view.update(cx, |view, cx| view.attach(window, cx));
                })
                .into_any_element();
        }
        Button::new(ids::COMPOSER_PLUS)
            .ghost()
            .icon(IconName::Plus)
            .idle(cx, !self.enabled)
            .tooltip(self.hint(PLUS_HINT))
            .dropdown_menu(move |menu, _, _| {
                let attach = view.clone();
                let clear = view.clone();
                let menu = menu
                    .item(
                        PopupMenuItem::new(MENTION_LABEL)
                            .icon(IconName::Paperclip)
                            .on_click(move |_, window, cx| {
                                attach.update(cx, |view, cx| view.attach(window, cx));
                            }),
                    )
                    .separator()
                    .label(COMMANDS_LABEL);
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
                    .item(
                        PopupMenuItem::new(format!("{}…", CLEAR.label))
                            .icon(CLEAR.icon)
                            .danger()
                            .on_click(move |_, window, cx| {
                                clear.update(cx, |view, cx| view.confirm_clear(window, cx));
                            }),
                    )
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
            .ghost()
            .icon(IconName::ShieldCheck)
            .label(current.label())
            .dropdown_caret(self.room > Room::Tight)
            .idle(cx, locked)
            .tooltip(MODE_HINT)
            .flex_shrink_1()
            .min_w_0();
        button
            .dropdown_menu(move |menu, _, _| {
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
        let label = current.map_or(MODEL_LABEL, ModelChoice::label);
        let button = Button::new(ids::COMPOSER_MODEL)
            .ghost()
            .icon(IconName::Cpu)
            .dropdown_caret(self.room > Room::Tight)
            .idle(cx, !self.enabled)
            .tooltip(self.hint(MODEL_HINT));
        let button = if self.room > Room::Tight {
            button.label(label)
        } else {
            button
        };
        button
            .dropdown_menu(move |menu, _, _| {
                ModelChoice::ALL.into_iter().fold(menu, |menu, model| {
                    let view = view.clone();
                    menu.item(
                        PopupMenuItem::new(model.label())
                            .checked(current == Some(model))
                            .on_click(move |_, _, cx| {
                                view.update(cx, |view, cx| {
                                    view.run_command(&slash::model_command(model), cx);
                                });
                            }),
                    )
                })
            })
            .into_any_element()
    }

    pub fn goal(&self, on: bool, cx: &Context<SessionView>) -> AnyElement {
        let ring = cx.theme().ring;
        let button = Button::new(ids::COMPOSER_GOAL)
            .outline()
            .icon(IconName::Target)
            .selected(on)
            .idle(cx, !self.enabled)
            .tooltip(self.hint(GOAL_HINT))
            .when(self.enabled, |button| {
                button.border_color(crate::fill::ring(cx)).text_color(ring)
            })
            .on_click(cx.listener(|view, _, window, cx| view.toggle_goal_mode(window, cx)));
        if self.room == Room::Roomy {
            button.label(GOAL_LABEL).into_any_element()
        } else {
            button.into_any_element()
        }
    }
}

fn command_item(command: Command) -> PopupMenuItem {
    PopupMenuItem::element(move |_, cx| command_row(command, cx))
}

pub fn command_row(command: Command, cx: &App) -> gpui_kit::Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .gap(space::S2)
        .child(row_icon(command.icon).text_color(theme.muted_foreground))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(SharedString::from(command.label)),
        )
        .child(
            div()
                .type_meta()
                .font_family(theme.mono_font_family.clone())
                .text_color(theme.muted_foreground)
                .child(SharedString::from(command.text)),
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
