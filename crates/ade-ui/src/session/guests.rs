use ade_core::{Ability, Can, GuestCommand, Setting, SettingKind, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use super::controls::Controls;
use crate::ids;
use crate::tokens::{Type, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;

const CHOSEN: [SettingKind; 3] = [SettingKind::Mode, SettingKind::Model, SettingKind::Effort];
const BETWEEN: &str = " · ";

fn word_of(kind: SettingKind) -> &'static str {
    match kind {
        SettingKind::Mode => say::session::permissions(),
        SettingKind::Model => say::session::model(),
        SettingKind::Effort | SettingKind::Other => say::session::effort(),
    }
}

fn chosen_name(setting: &Setting) -> &str {
    let chosen = setting.chosen();
    chosen.map_or_else(|| word_of(setting.kind), |choice| &choice.name)
}

fn shown(can: &Can) -> Vec<&Setting> {
    let is_the_first = |setting: &&Setting| {
        let first = can.setting(setting.kind);
        CHOSEN.contains(&setting.kind) && first.is_some_and(|first| first.id == setting.id)
    };
    can.settings.iter().filter(is_the_first).collect()
}

fn said(settings: &[&Setting]) -> String {
    let names: Vec<&str> = settings.iter().map(|it| chosen_name(it)).collect();
    names.join(BETWEEN)
}

fn can_of(session: &TaskSession) -> Option<&Can> {
    session.guest.as_ref().map(|guest| &guest.can)
}

pub(super) fn wants_a_word(session: &TaskSession) -> bool {
    let guest = session.guest.as_ref();
    guest.is_some_and(|guest| !guest.always_asks)
}

impl SessionView {
    pub(super) fn shown_can(&self, ability: Ability, cx: &App) -> bool {
        let state = self.cockpit.read(cx).state();
        let session = self.shown.and_then(|id| state.session(id));
        session.is_some_and(|session| session.can(ability))
    }
}

impl Controls<'_> {
    pub fn choices_of_the_guest(&self, cx: &App) -> Option<AnyElement> {
        let settings = shown(can_of(self.session)?);
        if settings.is_empty() {
            return None;
        }
        let (view, session) = (self.view.clone(), self.session.id);
        let names: Vec<&str> = settings.iter().map(|it| word_of(it.kind)).collect();
        let tooltip = SharedString::from(names.join(", "));
        let label = said(&settings);
        let settings: Vec<Setting> = settings.into_iter().cloned().collect();
        let button = Button::new(ids::COMPOSER_CHOICES)
            .map(|button| self.set(button, cx))
            .label(label)
            .opens(cx)
            .flex_shrink_1()
            .min_w_0()
            .idle(cx, !self.enabled)
            .tooltip(match self.enabled {
                true => tooltip,
                false => self.blocked.into(),
            })
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                let menu = menu.scrollable(true);
                settings
                    .iter()
                    .enumerate()
                    .fold(menu, |menu, (at, setting)| {
                        let menu = match at {
                            0 => menu,
                            _ => menu.separator(),
                        };
                        let menu = menu.label(word_of(setting.kind));
                        setting.choices.iter().fold(menu, |menu, choice| {
                            let (view, id) = (view.clone(), setting.id.clone());
                            let value = choice.value.clone();
                            let item = PopupMenuItem::new(choice.name.clone());
                            let item = item.checked(value == setting.now);
                            menu.item(item.on_click(move |_, _, cx| {
                                let (id, value) = (id.clone(), value.clone());
                                view.update(cx, |view, cx| {
                                    view.cockpit.update(cx, |cockpit, _| {
                                        cockpit.choose_for_the_guest(session, id, value);
                                    });
                                });
                            }))
                        })
                    })
            });
        let button = div().flex_shrink_1().min_w_0().child(button);
        Some(button.into_any_element())
    }

    pub fn plus_of_the_guest(&self, cx: &App) -> AnyElement {
        let commands: Vec<GuestCommand> = can_of(self.session)
            .filter(|_| self.session.can(Ability::HasCommands))
            .map(|can| can.commands.clone())
            .unwrap_or_default();
        if commands.is_empty() {
            return self.plus(false, cx);
        }
        let view = self.view.clone();
        Button::new(ids::COMPOSER_PLUS)
            .map(|button| self.set(button, cx))
            .icon(IconName::Plus)
            .idle(cx, !self.enabled)
            .tooltip(self.hint(say::session::files_and_commands()))
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                let attach = view.clone();
                let files = PopupMenuItem::new(say::session::add_files_dots());
                let menu = menu
                    .scrollable(true)
                    .item(files.on_click(move |_, window, cx| {
                        attach.update(cx, |view, cx| view.attach(window, cx));
                    }))
                    .separator();
                commands.iter().fold(menu, |menu, command| {
                    let view = view.clone();
                    let text = ["/", &command.name].concat();
                    let item = PopupMenuItem::new(text.clone());
                    menu.item(item.on_click(move |_, _, cx| {
                        view.update(cx, |view, cx| {
                            view.run_command(&text, cx);
                        });
                    }))
                })
            })
            .into_any_element()
    }
}

pub(super) fn may_not_ask(cx: &App) -> AnyElement {
    div()
        .id(ids::COMPOSER_MAY_NOT_ASK)
        .flex_none()
        .px(space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .tooltip(|window, cx| {
            Tooltip::new(say::guests::usta_stops_it_afterwards()).build(window, cx)
        })
        .child(say::guests::may_not_ask())
        .test_support()
        .into_any_element()
}

fn next_choice(setting: &Setting) -> Option<String> {
    let at = setting
        .choices
        .iter()
        .position(|it| it.value == setting.now);
    let next = at.map_or(0, |at| (at + 1) % setting.choices.len().max(1));
    setting.choices.get(next).map(|choice| choice.value.clone())
}

impl SessionView {
    pub(super) fn cycles_for_the_guest(
        &mut self,
        session: &TaskSession,
        kind: SettingKind,
        cx: &mut Context<Self>,
    ) {
        let setting = can_of(session).and_then(|can| can.setting(kind));
        let Some((id, next)) = setting.and_then(|it| Some((it.id.clone(), next_choice(it)?)))
        else {
            return;
        };
        self.cockpit.update(cx, |cockpit, _| {
            cockpit.choose_for_the_guest(session.id, id, next);
        });
    }
}

#[cfg(test)]
mod tests {
    use ade_core::SettingChoice;

    use super::*;

    #[test]
    fn the_next_choice_of_a_guest_goes_around() {
        let choice = |value: &str| SettingChoice {
            value: value.to_owned(),
            name: value.to_uppercase(),
        };
        let mut setting = Setting {
            now: "ask".to_owned(),
            choices: vec![choice("ask"), choice("plan")],
            ..Setting::default()
        };
        assert_eq!(chosen_name(&setting), "ASK");
        assert_eq!(next_choice(&setting).as_deref(), Some("plan"));
        setting.now = "plan".to_owned();
        assert_eq!(next_choice(&setting).as_deref(), Some("ask"));
        setting.now = "yolo".to_owned();
        assert_eq!(chosen_name(&setting), say::session::effort());
        setting.choices.clear();
        assert_eq!(next_choice(&setting), None);
    }
}
