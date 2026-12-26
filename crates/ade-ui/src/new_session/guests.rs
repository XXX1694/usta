use ade_core::{AgentKind, Guest};
use ade_host::Described;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::h_flex;
use gpui_kit::component::input::InputState;
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, SharedString, Subscription, TestSupportExt, Window, div,
};

use super::NewSessionForm;
use crate::cockpit::{Availability, Choices, Cockpit};
use crate::folio::{blank, labelled};
use crate::ids;
use crate::page::hint;
use crate::prefs;
use crate::readiness::mend;
use crate::status::agent_name;
use crate::tokens::{Type, press, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;

pub(super) struct OwnAgent {
    name: Entity<InputState>,
    line: Entity<InputState>,
    was: Option<String>,
    _written: [Subscription; 2],
}

impl OwnAgent {
    fn guest(&self, cx: &App) -> Option<Guest> {
        let written = |field: &Entity<InputState>| field.read(cx).value().to_string();
        Described::own_guest(&written(&self.name), &written(&self.line))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Who {
    Kind(AgentKind),
    Guest(Guest),
}

impl Who {
    fn all(cx: &App) -> Vec<Self> {
        let known = ade_host::known_guests().iter().map(Described::guest);
        let own = prefs::read(cx).own_agents.clone();
        [Who::Kind(AgentKind::Claude)]
            .into_iter()
            .chain(known.map(Who::Guest))
            .chain([Who::Kind(AgentKind::Codex), Who::Kind(AgentKind::Shell)])
            .chain(own.into_iter().map(Who::Guest))
            .collect()
    }

    fn name(&self) -> String {
        match self {
            Who::Kind(kind) => agent_name(*kind).to_owned(),
            Who::Guest(guest) => guest.name.clone(),
        }
    }

    fn is_chosen(&self, choices: &Choices) -> bool {
        match self {
            Who::Kind(kind) => choices.agent == *kind,
            Who::Guest(guest) => {
                let chosen = choices.guest.as_ref();
                choices.agent == AgentKind::Acp && chosen.is_some_and(|it| it.id == guest.id)
            }
        }
    }

    fn is_missing(&self, cockpit: &Cockpit) -> bool {
        let availability = match self {
            Who::Kind(kind) => cockpit.availability(*kind),
            Who::Guest(guest) => cockpit.availability_of(guest),
        };
        availability == Availability::Missing
    }
}

fn row(name: &str, is_missing: bool) -> PopupMenuItem {
    let name = SharedString::from(name.to_owned());
    let said = match is_missing {
        true => format!("{name}, {}", say::new_session::not_installed()),
        false => name.to_string(),
    };
    PopupMenuItem::element(move |_, cx| {
        h_flex()
            .flex_1()
            .gap(space::S4)
            .child(div().flex_1().child(name.clone()))
            .children(is_missing.then(|| {
                div()
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .child(say::new_session::not_installed())
            }))
    })
    .accessibility_label(said)
}

impl NewSessionForm {
    pub(super) fn leaves_the_task(&self, cx: &App) -> bool {
        !self.takes_a_task() && !self.task.read(cx).value().trim().is_empty()
    }

    pub(super) fn takes_a_task(&self) -> bool {
        matches!(self.choices.agent, AgentKind::Claude | AgentKind::Acp)
    }

    pub fn cockpit(&self) -> &Entity<Cockpit> {
        &self.cockpit
    }

    pub(super) fn chosen_name(&self) -> String {
        match (&self.choices.guest, self.choices.agent) {
            (Some(guest), AgentKind::Acp) => guest.name.clone(),
            (_, agent) => agent_name(agent).to_owned(),
        }
    }

    pub(super) fn agents_menu(&self, cx: &Context<Self>) -> impl IntoElement {
        let (form, cockpit) = (cx.weak_entity(), self.cockpit.clone());
        let chosen = self.choices.clone();
        Button::new(ids::NEW_SESSION_AGENTS)
            .label(self.chosen_name())
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .opens(cx)
            .dropdown_menu(move |menu: PopupMenu, _, cx| {
                let all = Who::all(cx);
                let menu = all.into_iter().fold(menu.scrollable(true), |menu, who| {
                    let is_missing = who.is_missing(cockpit.read(cx));
                    let item = row(&who.name(), is_missing).checked(who.is_chosen(&chosen));
                    let form = form.clone();
                    menu.item(item.on_click(move |_, window, cx| {
                        let who = who.clone();
                        form.update(cx, |form, cx| form.takes(who, window, cx)).ok();
                    }))
                });
                let form = form.clone();
                let another = PopupMenuItem::new(say::new_session::another_agent());
                menu.separator()
                    .item(another.on_click(move |_, window, cx| {
                        form.update(cx, |form, cx| form.names_another(window, cx))
                            .ok();
                    }))
            })
    }

    fn takes(&mut self, who: Who, window: &mut Window, cx: &mut Context<Self>) {
        self.own = None;
        let asks = match who {
            Who::Guest(_) => say::new_session::what_should_the_agent_do(),
            Who::Kind(_) => say::new_session::what_should_claude_do(),
        };
        self.task
            .update(cx, |task, cx| task.set_placeholder(asks, window, cx));
        self.choose(
            |choices| match who {
                Who::Kind(kind) => {
                    choices.agent = kind;
                    choices.guest = None;
                }
                Who::Guest(guest) => {
                    choices.agent = AgentKind::Acp;
                    choices.guest = Some(guest);
                }
            },
            cx,
        );
        if !window.last_input_was_keyboard() {
            self.start_focus.focus(window, cx);
        }
    }

    fn chosen_own(&self) -> Option<&Guest> {
        let guest = self.choices.guest.as_ref();
        guest.filter(|guest| self.choices.agent == AgentKind::Acp && guest.line.is_some())
    }

    pub fn forget_the_agent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(gone) = self.chosen_own().map(|guest| guest.id.clone()) else {
            return;
        };
        prefs::change(cx, move |prefs| {
            prefs.own_agents.retain(|known| known.id != gone);
        });
        self.takes(Who::Kind(AgentKind::Claude), window, cx);
    }

    pub(super) fn forgets_the_agent(&self, cx: &Context<Self>) -> Option<Button> {
        self.chosen_own()?;
        let button = Button::new(ids::NEW_SESSION_OWN_REMOVE)
            .label(say::new_session::remove_the_agent())
            .word(cx.theme().muted_foreground, cx);
        Some(button.on_click(cx.listener(|form, _, window, cx| {
            form.forget_the_agent(window, cx);
        })))
    }

    pub fn take_guest(&mut self, guest: Guest, window: &mut Window, cx: &mut Context<Self>) {
        self.takes(Who::Guest(guest), window, cx);
    }

    fn names_another(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let own = self.chosen_own().cloned();
        let was = own.as_ref().map(|guest| guest.id.clone());
        let (known, runs) = own.map_or_else(Default::default, |guest| {
            (guest.name, guest.line.unwrap_or_default())
        });
        let field =
            |hint: &'static str, written: String, window: &mut Window, cx: &mut Context<Self>| {
                cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(hint)
                        .default_value(written)
                })
            };
        let name = field(say::new_session::name_of_the_agent(), known, window, cx);
        let line = field(say::new_session::command_for_example(), runs, window, cx);
        name.update(cx, |name, cx| name.focus(window, cx));
        let follows = |field: &Entity<InputState>, cx: &mut Context<Self>| {
            cx.observe(field, |_, _, cx| cx.notify())
        };
        self.own = Some(OwnAgent {
            _written: [follows(&name, cx), follows(&line, cx)],
            name,
            line,
            was,
        });
        cx.notify();
    }

    pub fn write_another(
        &mut self,
        (name, line): (&str, &str),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.names_another(window, cx);
        let Some(own) = &self.own else {
            return;
        };
        for (field, text) in [(&own.name, name), (&own.line, line)] {
            field.update(cx, |field, cx| {
                field.set_value(text.to_owned(), window, cx);
            });
        }
    }

    pub fn add_another(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(own) = &self.own else {
            return false;
        };
        let Some(guest) = own.guest(cx) else {
            return false;
        };
        let (added, was) = (guest.clone(), own.was.clone());
        prefs::change(cx, move |prefs| {
            let is_replaced =
                |known: &Guest| known.id == added.id || Some(&known.id) == was.as_ref();
            prefs.own_agents.retain(|known| !is_replaced(known));
            prefs.own_agents.push(added);
        });
        self.takes(Who::Guest(guest), window, cx);
        true
    }

    pub(super) fn is_naming_another(&self) -> bool {
        self.own.is_some()
    }

    pub(super) fn own_rows(&self, cx: &Context<Self>) -> Vec<Div> {
        let Some(own) = &self.own else {
            return Vec::new();
        };
        let name = blank(ids::NEW_SESSION_OWN_NAME, &own.name)
            .named(say::new_session::name_of_the_agent());
        let line = blank(ids::NEW_SESSION_OWN_LINE, &own.line)
            .named(say::new_session::command_of_the_agent())
            .code();
        let add = Button::new(ids::NEW_SESSION_OWN)
            .label(say::new_session::add_the_agent())
            .offered(cx.theme().foreground, cx)
            .idle(cx, own.guest(cx).is_none())
            .on_click(cx.listener(|form, _, window, cx| {
                form.add_another(window, cx);
            }));
        let told = hint(say::new_session::usta_speaks_acp_with_it(), cx);
        vec![
            labelled(say::new_session::name_of_the_agent(), name, cx),
            labelled(say::new_session::command_of_the_agent(), line, cx),
            labelled(
                "",
                h_flex()
                    .w_full()
                    .gap(space::S3)
                    .child(add)
                    .child(told.flex_1().min_w_0()),
                cx,
            ),
        ]
    }

    pub(super) fn is_untried(&self) -> bool {
        let guest = self.choices.guest.as_ref();
        let known = guest.and_then(|guest| ade_host::known_guest(&guest.id));
        known.is_some_and(|known| known.is_untried)
    }

    pub(super) fn missing_guest(&self, cx: &App) -> Option<&'static Described> {
        let guest = self.choices.guest.as_ref();
        let guest = guest.filter(|_| self.choices.agent == AgentKind::Acp)?;
        let is_missing = self.cockpit.read(cx).availability_of(guest) == Availability::Missing;
        ade_host::known_guest(&guest.id).filter(|_| is_missing)
    }

    pub(super) fn guest_row(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let missing = self.missing_guest(cx)?;
        let again = Button::new(ids::NEW_SESSION_LOOK_AGAIN)
            .label(say::readiness::check_again())
            .offered(cx.theme().foreground, cx)
            .track_focus(&self.mend_focus)
            .on_click(cx.listener(|form, _, _, cx| {
                form.cockpit
                    .update(cx, |cockpit, cx| cockpit.check_readiness(cx));
            }));
        let command = missing.install.as_ref();
        let command = command.map(|line| mend::to_copy(line.clone().into(), cx));
        let title = say::new_session::not_on_this_mac(&missing.name);
        let row = gpui_kit::component::v_flex()
            .id(ids::NEW_SESSION_IN_THE_WAY)
            .w_full()
            .pt(space::S2)
            .gap(space::S2)
            .child(div().type_body().child(title))
            .children(command)
            .child(h_flex().child(again))
            .test_support();
        Some(labelled("", row, cx).into_any_element())
    }

    pub(super) fn may_not_ask(&self) -> bool {
        let guest = self.choices.guest.as_ref();
        self.choices.agent == AgentKind::Acp && guest.is_some_and(|guest| !guest.always_asks)
    }
}
