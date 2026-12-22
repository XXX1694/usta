use ade_board::{Scenario, Variant};
use ade_devices::{Orientation, TextSize, Theme};
use ade_mcp::Listed;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, SharedString, Stateful, TestSupportExt, Window, div,
};

use super::form::{Home, MOST_VARIANTS, StartForm, offered, platform_of};
use super::past::{self, EARLIER};
use super::words::{lanes, listed, platform};
use crate::choice::{Hang, Options, choice};
use crate::folio::{blank, measure};
use crate::format::counted;
use crate::ids;
use crate::page::{self, Leaf, Opening};
use crate::tokens::{Type, board, leaf as paper, press, space};
use crate::widgets::{Idle as _, empty_state, quiet};
use crate::words::Words as _;

const TITLE: &str = "Run on several devices";
const NO_PROJECT: &str = "Add a project first, its scenarios are run here.";
const NONE: &str = "No scenarios yet";
const NONE_NOTE: &str =
    "An agent walks through the app once, and Usta repeats the steps on every device without it.";
const ASK: &str = "Ask the agent for one";
const ASK_TEXT: &str = "Walk through the main path of the app on a device with Usta's device tools, between verify_begin and verify_finish, then save it with scenario_save so that it can be repeated on several devices.";
const OPEN_A_SESSION: &str = "Open a session of this project first";
const LOOKING: &str = "Looking for the devices of this Mac";
const OFF: &str = "Off. It is started for the run and shut down again";
const ON: &str = "On";
const A_PAGE: &str = "A page of its own for every variant";
const AS_IT_IS: &str = "As it is";
const START: &str = "Run";
const SECRET_NOTE: &str = "Used for this run only, never written down";
const LANGUAGES: [(&str, &str); 7] = [
    ("en", "English"),
    ("ru", "Russian"),
    ("kk", "Kazakh"),
    ("de", "German"),
    ("ar", "Arabic"),
    ("zh-Hans", "Chinese"),
    ("ja", "Japanese"),
];

pub(super) fn about(scenario: &Scenario) -> String {
    let on: Vec<&str> = scenario
        .apps
        .keys()
        .map(|app| platform(app.word()))
        .collect();
    let steps = counted(scenario.steps.len(), "step");
    let mut said = format!("{steps}, on {}", listed(&on));
    if !scenario.about.is_empty() {
        said = format!("{}. {said}", scenario.about.trim_end_matches('.'));
    }
    said
}

fn note_of(device: &Listed, form: &StartForm, cx: &App) -> String {
    let kind = platform_of(device).map(|kind| platform(kind.word()));
    let kind = kind.unwrap_or_default();
    if !device.ready {
        return device.about.clone();
    }
    if !form.plays_on(device, cx) {
        return format!("The scenario names no app for {kind}");
    }
    match kind {
        "the web" => A_PAGE.to_owned(),
        kind if device.is_on => format!("{kind}. {ON}"),
        kind => format!("{kind}. {OFF}"),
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
        .accessibility_label(device.name.clone())
        .when(!able, |switch| switch.tab_stop(false))
        .on_click(cx.listener(move |this, wanted: &bool, _, cx| {
            this.pick(&id, *wanted && able, cx);
        }));
    page::entry(ids::board_device_row(&device.id))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .type_body()
                        .when(!able, |name| name.text_color(cx.theme().muted_foreground))
                        .child(SharedString::from(device.name.clone())),
                )
                .child(page::hint(note_of(device, form, cx), cx)),
        )
        .children(able.then(|| div().flex_none().child(switch)))
}

fn part<T: Copy + PartialEq + 'static>(
    at: usize,
    name: &'static str,
    (current, all): (Option<T>, &[T]),
    word: impl Fn(T) -> String,
    set: impl Fn(&mut Variant, Option<T>) + 'static,
    cx: &Context<StartForm>,
) -> AnyElement {
    let options: Vec<Option<T>> = [None]
        .into_iter()
        .chain(all.iter().copied().map(Some))
        .collect();
    let label = |option: Option<T>| option.map_or_else(|| name.to_owned(), &word);
    let form = cx.entity();
    choice(
        ids::board_variant(at, name),
        Hang::Start,
        Options::named(current, &options, label),
        move |wanted, cx| {
            form.update(cx, |form, cx| {
                form.change_variant(at, |variant| set(variant, wanted), cx);
            });
        },
        cx,
    )
    .into_any_element()
}

fn variant_row(
    form: &StartForm,
    at: usize,
    variant: &Variant,
    cx: &Context<StartForm>,
) -> Stateful<Div> {
    let known = LANGUAGES.iter().map(|(code, _)| *code);
    let language = known
        .clone()
        .find(|code| variant.language.as_deref() == Some(*code));
    let languages: Vec<&'static str> = known.collect();
    let named = |code: &str| {
        let known = LANGUAGES.iter().find(|(known, _)| *known == code);
        known.map_or_else(|| code.to_owned(), |(_, name)| (*name).to_owned())
    };
    let choices = h_flex()
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .gap(space::S3)
        .child(part(
            at,
            "Theme",
            (variant.theme, &Theme::ALL),
            |theme| format!("{} theme", capital(theme.word())),
            |variant, theme| variant.theme = theme,
            cx,
        ))
        .child(part(
            at,
            "Text size",
            (variant.text_size, &TextSize::ALL),
            |size| format!("{} text", capital(size.word())),
            |variant, size| variant.text_size = size,
            cx,
        ))
        .child(part(
            at,
            "Language",
            (language, languages.as_slice()),
            named,
            |variant, language| variant.language = language.map(str::to_owned),
            cx,
        ))
        .child(part(
            at,
            "Orientation",
            (variant.orientation, &Orientation::ALL),
            |way| capital(way.word()),
            |variant, way| variant.orientation = way,
            cx,
        ));
    let words = variant.words();
    let name = if words.is_empty() {
        AS_IT_IS.to_owned()
    } else {
        capital(&words)
    };
    let remove = (form.variants.len() > 1).then(|| {
        Button::new(ids::board_variant(at, "remove"))
            .ghost()
            .icon(IconName::X)
            .text_color(cx.theme().muted_foreground)
            .accessibility_label(format!("Remove {name}"))
            .tooltip("Remove this variant")
            .on_click(cx.listener(move |this, _, _, cx| this.drop_variant(at, cx)))
    });
    page::entry(ids::board_variant(at, "row"))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().type_body().child(SharedString::from(name)))
                .child(choices.type_meta()),
        )
        .children(remove)
}

pub(super) fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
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
        page::entry(ids::setting("scenario")).child(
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
            return vec![page::quiet_row("board-looking", LOOKING, cx)];
        };
        let picked: Vec<&str> = self.picked(cx).iter().map(|it| it.id.as_str()).collect();
        offered(devices)
            .into_iter()
            .map(|device| device_row(self, device, picked.contains(&device.id.as_str()), cx))
            .collect()
    }

    fn secret_fields(&self, leaf: Leaf, cx: &Context<Self>) -> Vec<AnyElement> {
        let notes = self.chosen(cx).map(|(_, scenario)| &scenario.secrets);
        self.secrets()
            .iter()
            .map(|(name, input)| {
                let note = notes.and_then(|notes| notes.get(name)).cloned();
                let note = note.filter(|note| !note.is_empty());
                let note = note.map_or_else(
                    || SECRET_NOTE.to_owned(),
                    |note| format!("{}. {SECRET_NOTE}", capital(&note)),
                );
                let field = v_flex()
                    .w_full()
                    .max_w(board::STEPS.end)
                    .child(blank(ids::board_secret(name), input).named(capital(name)))
                    .child(page::hint(note, cx).pt(space::S1));
                page::chapter(leaf, capital(name), field, cx).into_any_element()
            })
            .collect()
    }

    fn total(&self, leaf: Leaf, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let (count, together) = self.count(cx);
        let lacks = self.lacks(cx);
        let words = match (&lacks, count) {
            (Some(lacks), _) => lacks.clone(),
            (None, count) if count <= together => lanes(count),
            (None, count) => format!(
                "{}, {together} at once on this Mac, the rest waits its turn",
                lanes(count)
            ),
        };
        let note = self.desk.read(cx).limit().words();
        let is_starting = self.desk.read(cx).is_starting();
        let label = match count {
            0 => START.to_owned(),
            count => format!("{START} on {}", lanes(count)),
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
            .child(
                div()
                    .id(ids::BOARD_TOTAL)
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(words))
                    .tooltip(move |window, cx| Tooltip::new(note.clone()).build(window, cx))
                    .test_support(),
            );
        let body = v_flex()
            .w_full()
            .gap(space::S3)
            .child(row)
            .children(trouble.map(|trouble| {
                div()
                    .id(ids::BOARD_START_TROUBLE)
                    .type_meta()
                    .text_color(theme.danger)
                    .child(SharedString::from(trouble))
                    .test_support()
            }));
        leaf.row(None, body).pt(paper::SECTION)
    }

    fn variants(&self, leaf: Leaf, cx: &Context<Self>) -> Div {
        let rows = self.variants.iter().enumerate();
        let rows: Vec<Stateful<Div>> = rows
            .map(|(at, variant)| variant_row(self, at, variant, cx))
            .collect();
        let full = self.variants.len() >= MOST_VARIANTS;
        let add = Button::new(ids::BOARD_ADD_VARIANT)
            .label("Add a variant")
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .idle(cx, full)
            .on_click(cx.listener(|this, _, _, cx| {
                let dark = Variant {
                    theme: Some(Theme::Dark),
                    ..Variant::default()
                };
                this.add_variant(dark, cx);
            }));
        let body = page::ruled(rows, cx).child(h_flex().pt(space::S2).child(add));
        page::chapter(leaf, "Variants", body, cx)
    }

    fn earlier(&self, leaf: Leaf, cx: &Context<Self>) -> Option<Div> {
        let all = self.desk.read(cx).earlier();
        let today = past::today();
        let rows: Vec<Stateful<Div>> = all
            .iter()
            .take(board::EARLIER)
            .map(|past| past::row(&self.cockpit, past, today, cx))
            .collect();
        (!rows.is_empty()).then(|| page::section(leaf, EARLIER, rows, cx))
    }
}

pub(super) fn ask_the_agent(
    cockpit: &Entity<crate::cockpit::Cockpit>,
    home: &Home,
    cx: &App,
) -> Button {
    let (cockpit, session) = (cockpit.clone(), home.session);
    Button::new(ids::BOARD_NEW_SCENARIO)
        .label(ASK)
        .offered(cx.theme().foreground, cx)
        .idle(cx, session.is_none())
        .when(session.is_none(), |button| button.tooltip(OPEN_A_SESSION))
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
) -> Div {
    let ask = ask_the_agent(cockpit, home, cx).into_any_element();
    empty_state(NONE, Some(NONE_NOTE.into()), Some(ask), cx)
}

impl Render for StartForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ask_for_secrets(window, cx);
        let Some(home) = self.home(cx) else {
            return quiet(NO_PROJECT, cx).into_any_element();
        };
        let kept = match self.kept(cx) {
            None => return div().size_full().into_any_element(),
            Some(kept) => kept,
        };
        let is_empty = kept.as_ref().is_ok_and(Vec::is_empty);
        if is_empty && self.desk.read(cx).earlier().is_empty() {
            return no_scenarios(&self.cockpit, &home, cx).into_any_element();
        }
        let danger = cx.theme().danger;
        let broken = match kept {
            Err(why) => Some(why.clone()),
            Ok(kept) => kept.iter().find_map(|kept| {
                let why = kept.scenario.as_ref().err()?;
                Some(format!("{} cannot be read: {why}", kept.file))
            }),
        };
        let leaf = page::leaf(&self.cockpit, cx);
        let under = page::hint(format!("The scenarios of {}", home.name), cx).type_body();
        let usable = !self.usable(cx).is_empty();
        let column = leaf
            .column()
            .child(page::opening(
                leaf,
                Opening {
                    title: TITLE.into(),
                    sign: None,
                    under: Some(under.into_any_element()),
                    actions: None,
                },
            ))
            .children(broken.map(|why| page::remark(leaf, ids::SCENARIOS_PROBLEM, why, danger)));
        let column = if usable {
            column
                .child(page::section(leaf, "Scenario", [self.scenario_row(cx)], cx))
                .child(page::section(leaf, "Devices", self.device_rows(cx), cx))
                .child(self.variants(leaf, cx))
                .children(self.secret_fields(leaf, cx))
                .child(self.total(leaf, cx))
        } else {
            let ask = ask_the_agent(&self.cockpit, &home, cx).into_any_element();
            let none = v_flex()
                .items_start()
                .gap(space::S3)
                .pt(measure::ROW)
                .child(page::hint(NONE_NOTE, cx))
                .child(ask);
            column.child(page::chapter(leaf, "Scenario", none, cx))
        };
        let column = column.children(self.earlier(leaf, cx));
        page::scrolled("board-form", &self.scroll, column, cx).into_any_element()
    }
}
