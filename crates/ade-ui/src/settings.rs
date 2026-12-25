use ade_core::{Effort, ModelChoice, PermissionMode, Prefs, TextSize};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, ScrollHandle, SharedString, TestSupportExt, Window,
    div,
};

use crate::choice::{Hang, Options, choice};
use crate::cockpit::Cockpit;
use crate::fault::{Notice, Pane};
use crate::folio::measure;
use crate::ids;
use crate::key_caps::key_caps;
use crate::page::{self, Aside, Leaf, Opening};
use crate::prefs;
use crate::shortcuts::{self, Command};
use crate::tokens::{Type, size, space, width};
use crate::widgets::{Idle as _, inline_icon, mono};
use crate::words::Words as _;

mod history;
mod projects;
mod usta;

const FONT_STEP: f32 = 1.;

fn switch(
    id: &'static str,
    name: &'static str,
    on: bool,
    set: impl Fn(&mut Prefs, bool) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .child(
            Switch::new(ElementId::from((ElementId::from(id), "switch")))
                .accessibility_label(name)
                .checked(on)
                .small()
                .on_click(move |wanted: &bool, _, cx| {
                    let wanted = *wanted;
                    prefs::change(cx, |prefs| set(prefs, wanted));
                }),
        )
        .test_support()
}

fn motion_choice(chosen: Option<bool>, cx: &App) -> impl IntoElement {
    let reduced = cx.reduce_motion();
    h_flex()
        .gap(space::S2)
        .when(chosen.is_some(), |row| {
            row.child(
                Button::new(ids::SETTINGS_MOTION_SYSTEM)
                    .label(say::settings::follow_macos())
                    .word(cx.theme().muted_foreground, cx)
                    .on_click(|_, _, cx| prefs::change(cx, |prefs| prefs.reduce_motion = None)),
            )
        })
        .child(switch(
            ids::SETTINGS_REDUCE_MOTION,
            say::settings::reduce_motion(),
            reduced,
            |prefs, on| {
                prefs.reduce_motion = Some(on);
            },
        ))
}

fn motion_aside(chosen: Option<bool>) -> Aside {
    match chosen {
        None => Aside::told(say::settings::follows_macos()),
        Some(_) => Aside::default(),
    }
}

type Change = fn(&mut Prefs);

struct Stepper {
    ids: [&'static str; 3],
    shown: String,
    smaller: Option<Change>,
    larger: Option<Change>,
}

impl Stepper {
    fn of_the_terminal(chosen: &Prefs) -> Self {
        let has_room = |by: f32| {
            let wanted = chosen.terminal_font_size + by;
            let mut asked = chosen.clone();
            asked.terminal_font_size = wanted;
            asked.within_limits().terminal_font_size == wanted
        };
        Self {
            ids: [
                ids::SETTINGS_FONT_SMALLER,
                ids::SETTINGS_FONT_SIZE,
                ids::SETTINGS_FONT_LARGER,
            ],
            shown: format!("{:.0} px", chosen.terminal_font_size),
            smaller: has_room(-FONT_STEP)
                .then_some(|prefs: &mut Prefs| prefs.terminal_font_size -= FONT_STEP),
            larger: has_room(FONT_STEP)
                .then_some(|prefs: &mut Prefs| prefs.terminal_font_size += FONT_STEP),
        }
    }

    fn of_the_text(chosen: TextSize) -> Self {
        Self {
            ids: [
                ids::SETTINGS_TEXT_SMALLER,
                ids::SETTINGS_TEXT_SIZE,
                ids::SETTINGS_TEXT_LARGER,
            ],
            shown: format!("{}%", chosen.percent()),
            smaller: chosen.smaller().map(|_| -> Change {
                |prefs| prefs.text_size = prefs.text_size.smaller().unwrap_or_default()
            }),
            larger: chosen.larger().map(|_| -> Change {
                |prefs| prefs.text_size = prefs.text_size.larger().unwrap_or_default()
            }),
        }
    }

    fn drawn(self, cx: &App) -> impl IntoElement + use<> {
        let step = |id: &'static str, icon: IconName, name: &'static str, by: Option<Change>| {
            Button::new(id)
                .ghost()
                .icon(inline_icon(icon))
                .text_color(cx.theme().muted_foreground)
                .tooltip(name)
                .idle(cx, by.is_none())
                .when_some(by, |button, by| {
                    button.on_click(move |_, _, cx| prefs::change(cx, by))
                })
        };
        let [smaller, shown, larger] = self.ids;
        h_flex()
            .mr(-space::ICON_EDGE)
            .gap(space::S1)
            .child(step(
                smaller,
                IconName::Minus,
                say::settings::smaller(),
                self.smaller,
            ))
            .child(
                mono(SharedString::from(self.shown), cx)
                    .id(shown)
                    .w(width::FIGURE)
                    .text_center()
                    .test_support(),
            )
            .child(step(
                larger,
                IconName::Plus,
                say::settings::larger(),
                self.larger,
            ))
    }
}

fn look(leaf: Leaf, chosen: &Prefs, cx: &App) -> Div {
    page::section(
        leaf,
        say::settings::look(),
        [page::setting(
            say::settings::text_size,
            Aside::told(say::settings::text_grows()),
            Stepper::of_the_text(chosen.text_size).drawn(cx),
            cx,
        )],
        cx,
    )
}

fn shortcut(command: &Command, window: &Window, cx: &App) -> Option<Div> {
    let caps = key_caps((command.action)().as_ref(), window, cx)?;
    Some(
        half()
            .gap(space::S3)
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .child(command.label),
            )
            .child(caps),
    )
}

fn half() -> Div {
    h_flex().flex_1().min_w_0().h(size::ROW_LG)
}

fn shortcuts_list(window: &Window, cx: &App) -> Div {
    let palette = shortcuts::the_palette();
    let mut left: Vec<Div> = [palette]
        .iter()
        .chain(&shortcuts::commands())
        .filter_map(|command| shortcut(command, window, cx))
        .collect();
    let mut right = left.split_off(left.len().div_ceil(2)).into_iter();
    let rows = left.into_iter().enumerate().map(|(at, first)| {
        h_flex()
            .id(ids::shortcut_row(at))
            .w_full()
            .gap(space::S6)
            .child(first)
            .child(right.next().unwrap_or_else(half))
    });
    v_flex().w_full().pt(measure::INDEX).children(rows)
}

fn new_sessions(leaf: Leaf, chosen: &Prefs, cx: &App) -> Div {
    page::section(
        leaf,
        say::settings::new_sessions(),
        [
            page::setting(
                say::settings::model,
                Aside::told(say::settings::newest()),
                choice(
                    ids::SETTINGS_MODEL,
                    Hang::End,
                    Options::known(chosen.default_model, &ModelChoice::ALL, ModelChoice::label),
                    |model, cx| prefs::change(cx, |prefs| prefs.default_model = model),
                    cx,
                ),
                cx,
            ),
            page::setting(
                say::settings::effort,
                Aside::default(),
                choice(
                    ids::SETTINGS_EFFORT,
                    Hang::End,
                    Options::known(chosen.default_effort, &Effort::ALL, Effort::label),
                    |effort, cx| prefs::change(cx, |prefs| prefs.default_effort = effort),
                    cx,
                ),
                cx,
            ),
            page::setting(
                say::settings::permissions,
                Aside::default(),
                choice(
                    ids::SETTINGS_MODE,
                    Hang::End,
                    Options::known(
                        chosen.default_mode,
                        &PermissionMode::ALL,
                        PermissionMode::label,
                    ),
                    |mode, cx| prefs::change(cx, |prefs| prefs.default_mode = mode),
                    cx,
                ),
                cx,
            ),
            page::setting(
                say::settings::orchestrator,
                Aside::told(say::settings::orchestrates()),
                switch(
                    ids::SETTINGS_ORCHESTRATOR,
                    say::settings::orchestrator(),
                    chosen.orchestrator,
                    |prefs, on| {
                        prefs.orchestrator = on;
                    },
                ),
                cx,
            ),
        ],
        cx,
    )
}

fn claude_code(leaf: Leaf, chosen: &Prefs, cx: &App) -> Div {
    page::section(
        leaf,
        say::settings::claude_code(),
        [page::setting(
            say::settings::device_tools,
            Aside {
                regret: Some(say::settings::device_tools_reach()),
                told: Some(say::settings::device_tools_told().into()),
            },
            switch(
                ids::SETTINGS_DEVICE_TOOLS,
                say::settings::device_tools_spoken(),
                chosen.allow_device_tools,
                |prefs, on| {
                    prefs.allow_device_tools = on;
                },
            ),
            cx,
        )],
        cx,
    )
}

fn terminal(leaf: Leaf, chosen: &Prefs, cx: &App) -> Div {
    page::section(
        leaf,
        say::settings::terminal(),
        [
            page::setting(
                say::settings::font_size,
                Aside::default(),
                Stepper::of_the_terminal(chosen).drawn(cx),
                cx,
            ),
            page::setting(
                say::settings::option_as_meta,
                Aside::told(say::settings::option_types()),
                switch(
                    ids::SETTINGS_OPTION_META,
                    say::settings::option_as_meta(),
                    chosen.option_as_meta,
                    |prefs, on| {
                        prefs.option_as_meta = on;
                    },
                ),
                cx,
            ),
        ],
        cx,
    )
}

fn attention(leaf: Leaf, chosen: &Prefs, cx: &App) -> Div {
    page::section(
        leaf,
        say::settings::system(),
        [
            page::setting(
                say::settings::notifications,
                Aside::told(say::settings::notifies()),
                h_flex()
                    .gap(space::S2)
                    .child(allowed_by_macos(cx))
                    .child(switch(
                        ids::SETTINGS_SYSTEM_NOTES,
                        say::settings::notifications(),
                        chosen.system_notifications,
                        |prefs, on| {
                            prefs.system_notifications = on;
                        },
                    )),
                cx,
            ),
            page::setting(
                say::settings::reduce_motion,
                motion_aside(chosen.reduce_motion),
                motion_choice(chosen.reduce_motion, cx),
                cx,
            ),
        ],
        cx,
    )
}

fn allowed_by_macos(cx: &App) -> Button {
    Button::new(ids::SETTINGS_MAC_NOTES)
        .label(say::settings::in_macos())
        .word(cx.theme().muted_foreground, cx)
        .tooltip(say::settings::may_be_blocked())
        .on_click(|_, _, cx| cx.open_url(Pane::Notifications.address()))
}

pub fn settings(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    let scroll = window
        .use_keyed_state(ids::SETTINGS_SCROLL, cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let leaf = page::leaf(cockpit, cx);
    let chosen = prefs::current(cx);
    let title = Opening {
        title: say::settings::settings().into(),
        sign: None,
        under: None,
        actions: None,
    };
    let problem = prefs::fault(cx)
        .map(|fault| Notice::on_a_page(ids::SETTINGS_FAULT, fault, cockpit, leaf, cx));
    let column = leaf
        .column()
        .id(ids::SETTINGS)
        .child(page::opening(leaf, title))
        .children(problem)
        .child(new_sessions(leaf, &chosen, cx))
        .child(claude_code(leaf, &chosen, cx))
        .child(look(leaf, &chosen, cx))
        .child(terminal(leaf, &chosen, cx))
        .child(attention(leaf, &chosen, cx))
        .child(projects::projects(leaf, cockpit, cx))
        .child(usta::usta(leaf, cockpit, &chosen, window, cx))
        .child(page::chapter(
            leaf,
            say::settings::shortcuts(),
            shortcuts_list(window, cx),
            cx,
        ))
        .test_support();
    page::scrolled(ids::SETTINGS_SCROLL, &scroll, column, cx).into_any_element()
}
