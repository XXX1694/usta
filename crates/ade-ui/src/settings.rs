use ade_core::{Effort, ModelChoice, PermissionMode, Prefs};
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
const FOLLOW_SYSTEM: &str = "Follow macOS";
const FOLLOWS_SYSTEM: &str = "Follows macOS until it is changed here";
const SMALLER: &str = "Smaller";
const LARGER: &str = "Larger";
const NEWEST: &str = "Always its latest version";
pub(crate) const ORCHESTRATES: &str = "The session plans and delegates, only subagents edit";
const DEVICE_TOOLS_REACH: &str = "Taps and typing too, without asking";
const DEVICE_TOOLS: &str =
    "Start, open, read, tap, type, swipe, capture. Drawing never asks. Agents started from now on";
const OPTION_TYPES: &str = "Off: Option types characters";
const IN_MACOS: &str = "In macOS…";
const MAY_BE_BLOCKED: &str = "macOS may block them. The Dock icon still jumps";
const NOTIFIES: &str = "When a session needs you and Usta is not in front";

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
                    .label(FOLLOW_SYSTEM)
                    .word(cx.theme().muted_foreground, cx)
                    .on_click(|_, _, cx| prefs::change(cx, |prefs| prefs.reduce_motion = None)),
            )
        })
        .child(switch(
            ids::SETTINGS_REDUCE_MOTION,
            "Reduce motion",
            reduced,
            |prefs, on| {
                prefs.reduce_motion = Some(on);
            },
        ))
}

fn motion_aside(chosen: Option<bool>) -> Aside {
    match chosen {
        None => Aside::told(FOLLOWS_SYSTEM),
        Some(_) => Aside::default(),
    }
}

fn font_size(current: f32, cx: &App) -> impl IntoElement {
    let step = |id: &'static str, icon: IconName, name: &'static str, by: f32| {
        let wanted = current + by;
        let allowed = Prefs {
            terminal_font_size: wanted,
            ..Prefs::default()
        }
        .within_limits()
        .terminal_font_size
            == wanted;
        Button::new(id)
            .ghost()
            .icon(inline_icon(icon))
            .text_color(cx.theme().muted_foreground)
            .tooltip(name)
            .idle(cx, !allowed)
            .on_click(move |_, _, cx| {
                prefs::change(cx, |prefs| prefs.terminal_font_size = wanted);
            })
    };
    h_flex()
        .mr(-space::ICON_EDGE)
        .gap(space::S1)
        .child(step(
            ids::SETTINGS_FONT_SMALLER,
            IconName::Minus,
            SMALLER,
            -FONT_STEP,
        ))
        .child(
            mono(SharedString::from(format!("{current:.0} px")), cx)
                .id(ids::SETTINGS_FONT_SIZE)
                .w(width::FIGURE)
                .text_center()
                .test_support(),
        )
        .child(step(
            ids::SETTINGS_FONT_LARGER,
            IconName::Plus,
            LARGER,
            FONT_STEP,
        ))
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
    let palette = Command {
        label: "Command palette",
        icon: IconName::Search,
        keywords: &[],
        action: || Box::new(shortcuts::OpenPalette),
    };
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
        "New sessions",
        [
            page::setting(
                "Model",
                Aside::told(NEWEST),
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
                "Effort",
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
                "Permissions",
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
                "Orchestrator",
                Aside::told(ORCHESTRATES),
                switch(
                    ids::SETTINGS_ORCHESTRATOR,
                    "Orchestrator",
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
        "Claude Code",
        [page::setting(
            "Allow device tools",
            Aside {
                regret: Some(DEVICE_TOOLS_REACH),
                told: Some(DEVICE_TOOLS.into()),
            },
            switch(
                ids::SETTINGS_DEVICE_TOOLS,
                "Allow device tools without asking",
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
        "Terminal",
        [
            page::setting(
                "Font size",
                Aside::default(),
                font_size(chosen.terminal_font_size, cx),
                cx,
            ),
            page::setting(
                "Option as Meta",
                Aside::told(OPTION_TYPES),
                switch(
                    ids::SETTINGS_OPTION_META,
                    "Option as Meta",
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
        "System",
        [
            page::setting(
                "Notifications",
                Aside::told(NOTIFIES),
                h_flex()
                    .gap(space::S2)
                    .child(allowed_by_macos(cx))
                    .child(switch(
                        ids::SETTINGS_SYSTEM_NOTES,
                        "Notifications",
                        chosen.system_notifications,
                        |prefs, on| {
                            prefs.system_notifications = on;
                        },
                    )),
                cx,
            ),
            page::setting(
                "Reduce motion",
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
        .label(IN_MACOS)
        .word(cx.theme().muted_foreground, cx)
        .tooltip(MAY_BE_BLOCKED)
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
        title: "Settings".into(),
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
        .child(terminal(leaf, &chosen, cx))
        .child(attention(leaf, &chosen, cx))
        .child(projects::projects(leaf, cockpit, cx))
        .child(usta::usta(leaf, cockpit, &chosen, window, cx))
        .child(page::chapter(
            leaf,
            "Shortcuts",
            shortcuts_list(window, cx),
            cx,
        ))
        .test_support();
    page::scrolled(ids::SETTINGS_SCROLL, &scroll, column, cx).into_any_element()
}
