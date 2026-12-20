use ade_core::{SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Window};

use super::SessionView;
use super::slash::{self, COMMANDS, Effort, MODELS};
use crate::ids;

const MODEL_LABEL: &str = "Model";
const EFFORT_LABEL: &str = "Effort";
const MODEL_HINT: &str = "Switch the model: /model";
const EFFORT_HINT: &str = "Change how hard Claude thinks: /effort";
const COMMANDS_HINT: &str = "Claude Code commands";
const GOAL_LABEL: &str = "Until done";
const GOAL_HINT: &str = "Keep working until what you wrote is done: /goal";
const GOAL_EMPTY: &str = "Write what done means, then press Until done";

pub(super) struct Controls<'a> {
    pub view: Entity<SessionView>,
    pub session: &'a TaskSession,
    pub effort: Option<Effort>,
    pub enabled: bool,
    pub blocked: &'static str,
}

impl Controls<'_> {
    fn hint(&self, ready: &'static str) -> &'static str {
        if self.enabled { ready } else { self.blocked }
    }

    pub fn model(&self) -> AnyElement {
        let view = self.view.clone();
        let current = slash::current_model(self.session.model.as_deref());
        let label = current.map_or(MODEL_LABEL, |model| model.label);
        Button::new(ids::COMPOSER_MODEL)
            .ghost()
            .icon(IconName::Cpu)
            .label(label)
            .dropdown_caret(true)
            .disabled(!self.enabled)
            .tooltip(self.hint(MODEL_HINT))
            .dropdown_menu(move |menu, _, _| {
                MODELS.into_iter().fold(menu, |menu, model| {
                    let view = view.clone();
                    menu.item(
                        PopupMenuItem::new(model.label)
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

    pub fn effort(&self) -> AnyElement {
        let view = self.view.clone();
        let current = self.effort;
        let session = self.session.id;
        let label = current.map_or(EFFORT_LABEL, Effort::label);
        Button::new(ids::COMPOSER_EFFORT)
            .ghost()
            .icon(IconName::Gauge)
            .label(label)
            .dropdown_caret(true)
            .disabled(!self.enabled)
            .tooltip(self.hint(EFFORT_HINT))
            .dropdown_menu(move |menu, _, _| {
                Effort::ALL.into_iter().fold(menu, |menu, effort| {
                    let view = view.clone();
                    menu.item(
                        PopupMenuItem::new(effort.label())
                            .checked(current == Some(effort))
                            .on_click(move |_, _, cx| {
                                view.update(cx, |view, cx| {
                                    view.pick_effort(session, effort, cx);
                                });
                            }),
                    )
                })
            })
            .into_any_element()
    }

    pub fn commands(&self) -> AnyElement {
        let view = self.view.clone();
        Button::new(ids::COMPOSER_COMMANDS)
            .ghost()
            .icon(IconName::SquareSlash)
            .disabled(!self.enabled)
            .tooltip(self.hint(COMMANDS_HINT))
            .dropdown_menu(move |menu, _, _| {
                COMMANDS.into_iter().fold(menu, |menu, command| {
                    let view = view.clone();
                    menu.item(
                        PopupMenuItem::new(command.label)
                            .icon(command.icon)
                            .on_click(move |_, _, cx| {
                                view.update(cx, |view, cx| view.run_command(command.text, cx));
                            }),
                    )
                })
            })
            .into_any_element()
    }

    pub fn goal(&self, written: bool, cx: &Context<SessionView>) -> AnyElement {
        let hint = match (self.enabled, written) {
            (false, _) => self.blocked,
            (true, false) => GOAL_EMPTY,
            (true, true) => GOAL_HINT,
        };
        Button::new(ids::COMPOSER_GOAL)
            .ghost()
            .icon(IconName::Target)
            .label(GOAL_LABEL)
            .disabled(!(self.enabled && written))
            .tooltip(hint)
            .on_click(cx.listener(|view, _, window, cx| view.send_goal(window, cx)))
            .into_any_element()
    }
}

impl SessionView {
    pub fn run_command(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.send_prompt(text, cx))
    }

    pub fn pick_effort(&mut self, session: SessionId, effort: Effort, cx: &mut Context<Self>) {
        if self.run_command(&effort.command(), cx) {
            self.efforts.insert(session, effort);
            cx.notify();
        }
    }

    pub fn effort_of(&self, session: SessionId) -> Option<Effort> {
        self.efforts.get(&session).copied()
    }

    pub fn send_goal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.composer.read(cx).value().to_string();
        let Some(command) = slash::goal_command(&written) else {
            return;
        };
        if self.run_command(&command, cx) {
            self.composer
                .update(cx, |composer, cx| composer.set_value("", window, cx));
        }
    }
}
