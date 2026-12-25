use ade_core::{Effort, ModelChoice, PermissionMode, Prefs};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, ScrollAnchor, ScrollHandle, TestSupportExt, Window,
    div,
};

use self::stepper::Stepper;
use crate::choice::{Hang, Options, choice};
use crate::cockpit::Cockpit;
use crate::connections::connections;
use crate::fault::{Notice, Pane};
use crate::folio::measure;
use crate::ids;
use crate::key_caps::key_caps;
use crate::page::{self, Aside, Leaf, Opening};
use crate::prefs;
use crate::shortcuts::{self, Command};
use crate::sounds;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;

mod fonts;
mod history;
mod looks;
mod projects;
mod stepper;
mod themes;
mod usage;
mod usta;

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
        [
            page::setting(
                say::settings::device_tools,
                Aside {
                    regret: Some(say::settings::device_tools_reach().into()),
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
            ),
            page::setting(
                say::settings::asks_before_final,
                Aside::told(say::settings::a_script_gets_around()),
                switch(
                    ids::SETTINGS_ASKS_BEFORE_FINAL,
                    say::settings::asks_before_final(),
                    chosen.asks_before_final,
                    |prefs, on| {
                        prefs.asks_before_final = on;
                    },
                ),
                cx,
            ),
        ],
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
                say::settings::sounds,
                Aside::told(say::settings::sounds_when()),
                sounds_choice(chosen.sounds, cx),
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

fn sounds_choice(on: bool, cx: &App) -> Div {
    let listen = Button::new(ids::SETTINGS_LISTEN)
        .label(say::settings::listen())
        .word(cx.theme().muted_foreground, cx)
        .on_click(|_, _, cx| sounds::listen(cx));
    let switch = switch(
        ids::SETTINGS_SOUNDS,
        say::settings::sounds(),
        on,
        |prefs, on| prefs.sounds = on,
    );
    h_flex().gap(space::S2).child(listen).child(switch)
}

fn allowed_by_macos(cx: &App) -> Button {
    Button::new(ids::SETTINGS_MAC_NOTES)
        .label(say::settings::in_macos())
        .word(cx.theme().muted_foreground, cx)
        .tooltip(say::settings::may_be_blocked())
        .on_click(|_, _, cx| cx.open_url(Pane::Notifications.address()))
}

fn comes_into_sight(chapter: &ScrollAnchor, window: &mut Window, cx: &mut App) {
    let page = window.current_view();
    chapter.scroll_to(window, cx);
    window.on_next_frame(move |_, cx| cx.notify(page));
}

pub fn settings(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    let scroll = window
        .use_keyed_state(ids::SETTINGS_SCROLL, cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let usage = window
        .use_keyed_state(ids::SETTINGS_USAGE_CHAPTER, cx, |_, _| {
            ScrollAnchor::for_handle(scroll.clone())
        })
        .read(cx)
        .clone();
    if cockpit.update(cx, |cockpit, _| cockpit.leads_to_usage()) {
        comes_into_sight(&usage, window, cx);
    }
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
        .children(connections(leaf, cockpit, cx))
        .child(looks::look(leaf, &chosen, cx))
        .child(terminal(leaf, &chosen, cx))
        .child(attention(leaf, &chosen, cx))
        .child(projects::projects(leaf, cockpit, cx))
        .child(
            usage::usage(leaf, cockpit, window, cx)
                .id(ids::SETTINGS_USAGE_CHAPTER)
                .anchor_scroll(Some(usage))
                .test_support(),
        )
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
