use ade_core::{Ability, Can, GuestCommand, Setting, SettingKind, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Context, Pixels, Role, SharedString, TestSupportExt, Window, div,
};

use super::SessionView;
use super::chosen::{Choice, Leaves, button_wide, least, letters_wide, said, whole};
use super::controls::Controls;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, size, space};
use crate::widgets::{Idle as _, row_icon};
use crate::words::Words as _;

const CHOSEN: [SettingKind; 3] = [SettingKind::Mode, SettingKind::Model, SettingKind::Effort];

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

fn words_of(settings: &[&Setting]) -> Vec<Choice> {
    let words = settings.iter().map(|setting| Choice {
        word: chosen_name(setting).to_owned(),
        leaves: Leaves::of(setting.kind),
    });
    words.collect()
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
    pub fn what_the_guest_may(
        &self,
        room: Pixels,
        window: &Window,
        cx: &App,
    ) -> [Option<AnyElement>; 2] {
        let settings = can_of(self.session).map(shown).unwrap_or_default();
        let (words, warns) = (words_of(&settings), wants_a_word(self.session));
        let mut left = room;
        let told = warns.then(|| {
            let spelled = letters_wide(say::guests::may_not_ask(), window) + space::S2 * 2.;
            let needed = match words.is_empty() {
                true => spelled,
                false => spelled + button_wide(&least(&words), window),
            };
            let has_room = room == Pixels::ZERO || needed <= room;
            left -= match has_room {
                true => spelled,
                false => size::ICON + space::S2 * 2.,
            };
            may_not_ask(has_room, cx)
        });
        let left = match room == Pixels::ZERO {
            true => room,
            false => left.max(layout::HAIRLINE),
        };
        [told, self.choices_of_the_guest(left, window, cx)]
    }

    fn choices_of_the_guest(&self, room: Pixels, window: &Window, cx: &App) -> Option<AnyElement> {
        let settings = shown(can_of(self.session)?);
        if settings.is_empty() {
            return None;
        }
        let (view, session) = (self.view.clone(), self.session.id);
        let names: Vec<&str> = settings.iter().map(|it| word_of(it.kind)).collect();
        let tooltip = SharedString::from(names.join(", "));
        let words = words_of(&settings);
        let (label, whole) = (said(&words, room, window), whole(&words));
        let tooltip = match label == whole {
            true => tooltip,
            false => whole.clone().into(),
        };
        let settings: Vec<Setting> = settings.into_iter().cloned().collect();
        let button = Button::new(ids::COMPOSER_CHOICES)
            .map(|button| self.set(button, cx))
            .label(label)
            .accessibility_label(whole)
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

fn may_not_ask(is_spelled: bool, cx: &App) -> AnyElement {
    div()
        .id(ids::COMPOSER_MAY_NOT_ASK)
        .flex_none()
        .px(space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .tooltip(move |window, cx| {
            let why = say::guests::usta_stops_it_afterwards();
            let told = match is_spelled {
                true => why.to_owned(),
                false => [say::guests::may_not_ask(), why].join("\n"),
            };
            Tooltip::new(told).build(window, cx)
        })
        .role(Role::Note)
        .aria_label(say::guests::may_not_ask())
        .map(|told| match is_spelled {
            true => told.child(say::guests::may_not_ask()),
            false => told.child(row_icon(IconName::ShieldAlert)),
        })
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
