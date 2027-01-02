use ade_board::Scenario;
use ade_mcp::Listed;
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Role, SharedString, Stateful, TestSupportExt, Window,
    div,
};

use super::form::{Home, StartForm, name_of, offered, platform_of};
use super::past;
use super::unread::unread;
use super::variants::capital;
use super::words::platform;
use crate::choice::{Hang, Options, choice};
use crate::folio::{blank, measure};
use crate::ids;
use crate::page::{self, Leaf, Opening};
use crate::projects;
use crate::tip;
use crate::tokens::{Type, board, leaf as paper, size, space};
use crate::widgets::{Idle as _, empty_state};
use crate::words::Words as _;

const ASK_TEXT: &str = "Walk through the main path of the app on a device with Usta's device tools, between verify_begin and verify_finish, then save it with scenario_save so that it can be repeated on several devices.";

pub(super) fn about(scenario: &Scenario) -> String {
    let on: Vec<&str> = scenario
        .apps
        .keys()
        .map(|app| platform(app.word()))
        .collect();
    let steps = say::crew::steps(scenario.steps.len());
    let about = scenario.about.trim_end_matches('.').to_owned();
    [about, steps, on.join(", ")]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn note_of(device: &Listed, form: &StartForm, cx: &App) -> String {
    let kind = platform_of(device).map(|kind| platform(kind.word()));
    let kind = kind.unwrap_or_default();
    if !device.ready {
        return say::again(&device.about).into_owned();
    }
    if !form.plays_on(device, cx) {
        return say::board::no_app_for(kind);
    }
    match kind {
        "web" => String::new(),
        _ if device.is_on => say::board::running().to_owned(),
        _ => say::board::started_for_run_then().to_owned(),
    }
}

fn named(name: &str, note: &str) -> String {
    match note {
        "" => name.to_owned(),
        note => format!("{name}. {note}"),
    }
}

fn device_row(
    form: &StartForm,
    device: &Listed,
    on: bool,
    cx: &Context<StartForm>,
) -> Stateful<Div> {
    let id = device.id.clone();
    let able = form.plays_on(device, cx);
    let switch = Switch::new(ids::board_device(&device.id))
        .checked(on)
        .small()
        .accessibility_label(name_of(device).to_owned())
        .when(!able, |switch| switch.tab_stop(false))
        .on_click(cx.listener(move |this, wanted: &bool, _, cx| {
            this.pick(&id, *wanted && able, cx);
        }));
    let note = note_of(device, form, cx);
    page::entry(ids::board_device_row(&device.id))
        .role(Role::Group)
        .aria_label(named(name_of(device), &note))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .type_body()
                        .when(!able, |name| name.text_color(cx.theme().muted_foreground))
                        .child(SharedString::from(name_of(device).to_owned())),
                )
                .when(!note.is_empty(), |name| name.child(page::hint(note, cx))),
        )
        .children(able.then(|| div().flex_none().child(switch)))
}

impl StartForm {
    fn scenario_row(&self, cx: &Context<Self>) -> Stateful<Div> {
        let usable = self.usable(cx);
        let chosen = self.chosen(cx);
        let at = usable
            .iter()
            .position(|(file, _)| chosen.is_some_and(|(chosen, _)| chosen == *file));
        let names: Vec<String> = usable.iter().map(|(_, it)| it.name.clone()).collect();
        let files: Vec<String> = usable.iter().map(|(file, _)| (*file).to_owned()).collect();
        let all: Vec<usize> = (0..names.len()).collect();
        let form = cx.entity();
        let pick = choice(
            ids::BOARD_SCENARIO,
            Hang::Start,
            Options::named(at.unwrap_or_default(), &all, |at| {
                names.get(at).cloned().unwrap_or_default()
            }),
            move |at, cx| {
                let Some(file) = files.get(at).cloned() else {
                    return;
                };
                form.update(cx, |form, cx| form.choose(&file, cx));
            },
            cx,
        );
        let says = chosen
            .map(|(_, scenario)| about(scenario))
            .unwrap_or_default();
        let row = page::entry(ids::setting("scenario"));
        row.role(Role::Group).aria_label(says.clone()).child(
            v_flex()
                .flex_1()
                .min_w_0()
                .items_start()
                .child(pick)
                .child(page::hint(says, cx)),
        )
    }

    fn device_rows(&self, cx: &Context<Self>) -> Vec<Stateful<Div>> {
        let Some(devices) = self.desk.read(cx).devices() else {
            return vec![page::quiet_row(
                "board-looking",
                say::board::looking_for_devices(),
                cx,
            )];
        };
        let picked: Vec<&str> = self.picked(cx).iter().map(|it| it.id.as_str()).collect();
        offered(devices)
            .into_iter()
            .map(|device| device_row(self, device, picked.contains(&device.id.as_str()), cx))
            .collect()
    }

    fn secret_fields(&self, leaf: Leaf, cx: &Context<Self>) -> Vec<AnyElement> {
        let notes = self.chosen(cx).map(|(_, scenario)| &scenario.secrets);
        let asked = self.empty_secret(cx);
        self.secrets()
            .iter()
            .map(|(name, input)| {
                let note = notes.and_then(|notes| notes.get(name)).cloned();
                let note = note.filter(|note| !note.is_empty());
                let note = note.map_or_else(
                    || say::board::used_for_this_run().to_owned(),
                    |note| format!("{}. {}", capital(&note), say::board::used_for_this_run()),
                );
                let field = v_flex()
                    .w_full()
                    .max_w(board::STEPS.end)
                    .child(
                        blank(ids::board_secret(name), input)
                            .named(capital(name))
                            .secret(),
                    )
                    .child(page::hint(note, cx).pt(space::S1))
                    .children((asked == Some(name)).then(|| {
                        let asks = SharedString::from(say::board::fill_in(capital(name)));
                        let hint = page::hint(asks.clone(), cx).pt(space::S1);
                        hint.test_text(asks)
                    }));
                page::chapter(leaf, capital(name), field, cx).into_any_element()
            })
            .collect()
    }

    fn total(&self, leaf: Leaf, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let (count, together) = self.count(cx);
        let lacks = self.lacks(cx);
        let words = match (&lacks, count) {
            (Some(_), _) if self.empty_secret(cx).is_some() => None,
            (Some(lacks), _) => Some(lacks.clone()),
            (None, count) if count <= together => Some(say::board::at_once(count)),
            (None, _) => Some(say::board::the_rest_waits(together)),
        };
        let note = say::again(&self.desk.read(cx).limit().words()).into_owned();
        let is_starting = self.desk.read(cx).is_starting();
        let label = match count {
            0 => say::board::run_it().to_owned(),
            count => say::board::run_on(count),
        };
        let trouble = self.desk.read(cx).trouble().map(str::to_owned);
        let row = h_flex()
            .gap(space::S4)
            .child(
                Button::new(ids::BOARD_START)
                    .label(label)
                    .commit(lacks.is_some() || is_starting, cx)
                    .loading(is_starting)
                    .on_click(cx.listener(|this, _, window, cx| this.start(window, cx))),
            )
            .children(words.map(|words| {
                div()
                    .id(ids::BOARD_TOTAL)
                    .role(Role::Label)
                    .aria_label(words.clone())
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(words))
                    .tooltip(tip::shown(note))
                    .test_support()
            }));
        let body = v_flex()
            .w_full()
            .gap(space::S3)
            .child(row)
            .children(trouble.map(|trouble| {
                div()
                    .id(ids::BOARD_START_TROUBLE)
                    .role(Role::Alert)
                    .aria_label(trouble.clone())
                    .type_meta()
                    .text_color(theme.danger)
                    .child(SharedString::from(trouble))
                    .test_support()
            }));
        leaf.row(body).pt(paper::SECTION)
    }

    fn earlier(&self, leaf: Leaf, cx: &Context<Self>) -> Option<Div> {
        let all = self.desk.read(cx).earlier();
        let today = past::today();
        let rows: Vec<Stateful<Div>> = all
            .iter()
            .take(board::EARLIER)
            .map(|past| {
                let row = past::row(&self.cockpit, past, today, cx);
                past::entry(past, row.min_h(size::ROW_TWO))
            })
            .collect();
        (!rows.is_empty()).then(|| page::section(leaf, say::board::earlier_runs(), rows, cx))
    }
}

pub(super) fn ask_the_agent(
    cockpit: &Entity<crate::cockpit::Cockpit>,
    home: &Home,
    cx: &App,
) -> Button {
    let (cockpit, session) = (cockpit.clone(), home.session);
    Button::new(ids::BOARD_NEW_SCENARIO)
        .label(say::board::ask_agent())
        .offered(cx.theme().foreground, cx)
        .idle(cx, session.is_none())
        .when(session.is_none(), |button| {
            button.tooltip(say::board::open_session_of_this())
        })
        .on_click(move |_, _, cx| {
            let Some(session) = session else {
                return;
            };
            cockpit.update(cx, |cockpit, cx| {
                cockpit.open_session(session, cx);
                cockpit.offer_draft(session, ASK_TEXT.to_owned(), cx);
            });
        })
}

pub(super) fn no_scenarios(
    cockpit: &Entity<crate::cockpit::Cockpit>,
    home: &Home,
    cx: &App,
) -> AnyElement {
    let ask = ask_the_agent(cockpit, home, cx).into_any_element();
    div()
        .size_full()
        .id(ids::BOARD_EMPTY)
        .role(Role::Group)
        .aria_label(say::board::no_scenarios_yet())
        .child(empty_state(say::board::no_scenarios_yet(), Some(ask), cx))
        .test_support()
        .into_any_element()
}

impl Render for StartForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ask_for_secrets(window, cx);
        let Some(home) = self.home(cx) else {
            let add = projects::adds(&self.cockpit, cx).into_any_element();
            let told = say::board::no_projects_yet();
            return empty_state(told, Some(add), cx).into_any_element();
        };
        let kept = match self.kept(cx) {
            None => return div().size_full().into_any_element(),
            Some(kept) => kept,
        };
        let is_empty = kept.as_ref().is_ok_and(Vec::is_empty);
        if is_empty && self.desk.read(cx).earlier().is_empty() {
            return no_scenarios(&self.cockpit, &home, cx);
        }
        let danger = cx.theme().danger;
        let broken = kept.as_ref().ok().and_then(|kept| {
            kept.iter().find_map(|kept| {
                let why = kept.scenario.as_ref().err()?;
                Some(say::board::cannot_be_read(&kept.file, why))
            })
        });
        let leaf = page::leaf(&self.cockpit, cx);
        let away = kept
            .as_ref()
            .err()
            .map(|why| unread(&self.cockpit, (home.project, &home.root), why, leaf));
        let under = page::hint(home.name.clone(), cx).type_body();
        let usable = !self.usable(cx).is_empty();
        let column = leaf
            .column()
            .child(page::opening(
                leaf,
                Opening {
                    title: say::board::new_run().into(),
                    sign: None,
                    under: Some(under.into_any_element()),
                    actions: None,
                },
            ))
            .children(broken.map(|why| page::remark(leaf, ids::SCENARIOS_PROBLEM, why, danger)));
        let column = if let Some(away) = away {
            column.child(away)
        } else if usable {
            column
                .child(page::section(
                    leaf,
                    say::board::scenario(),
                    [self.scenario_row(cx)],
                    cx,
                ))
                .child(page::section(
                    leaf,
                    say::board::devices(),
                    self.device_rows(cx),
                    cx,
                ))
                .child(self.variant_rows(leaf, cx))
                .children(self.secret_fields(leaf, cx))
                .child(self.total(leaf, cx))
        } else {
            let ask = ask_the_agent(&self.cockpit, &home, cx).into_any_element();
            let none = v_flex().items_start().pt(measure::ROW).child(ask);
            column.child(page::chapter(leaf, say::board::scenario(), none, cx))
        };
        let column = column.children(self.earlier(leaf, cx));
        page::scrolled("board-form", &self.scroll, column, cx).into_any_element()
    }
}
