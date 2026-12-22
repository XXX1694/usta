use crate::widgets::Idle as _;
use ade_core::{Effort, ModelChoice, PermissionMode};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, SharedString, TestSupportExt, Window, div};

use crate::choice::{Fit, choice};
use crate::ids;
use crate::page;
use crate::prefs;
use crate::shortcuts;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{inline_icon, mono, section_label};

const FONT_STEP: f32 = 1.;
const FOLLOW_SYSTEM: &str = "Use macOS setting";

fn row(label: &'static str, hint: &'static str, control: impl IntoElement, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .py(space::S2)
        .gap(space::S6)
        .justify_between()
        .border_b_1()
        .border_color(theme.border)
        .child(
            v_flex()
                .min_w_0()
                .gap(space::S0_5)
                .child(label)
                .when(!hint.is_empty(), |text| {
                    text.child(
                        div()
                            .type_meta()
                            .text_color(theme.muted_foreground)
                            .child(hint),
                    )
                }),
        )
        .child(div().flex_none().child(control))
}

fn section(title: &'static str, rows: impl IntoIterator<Item = Div>, cx: &App) -> Div {
    v_flex()
        .w_full()
        .child(section_label(title, cx).pb(space::S1))
        .children(rows)
}

fn switch(
    id: &'static str,
    on: bool,
    set: impl Fn(&mut ade_core::Prefs, bool) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .child(
            Switch::new(ElementId::from((ElementId::from(id), "switch")))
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
                    .ghost()
                    .label(FOLLOW_SYSTEM)
                    .on_click(|_, _, cx| prefs::change(cx, |prefs| prefs.reduce_motion = None)),
            )
        })
        .child(switch(ids::SETTINGS_REDUCE_MOTION, reduced, |prefs, on| {
            prefs.reduce_motion = Some(on);
        }))
}

fn motion_hint(chosen: Option<bool>) -> &'static str {
    match chosen {
        None => {
            "Stops breathing marks, slides and unfolding. Follows the macOS setting until you change it here."
        }
        Some(_) => "Stops breathing marks, slides and unfolding. Chosen here, not by macOS.",
    }
}

fn font_size(current: f32, cx: &App) -> impl IntoElement {
    let step = |id: &'static str, icon: IconName, by: f32| {
        let wanted = current + by;
        let allowed = ade_core::Prefs {
            terminal_font_size: wanted,
            ..ade_core::Prefs::default()
        }
        .within_limits()
        .terminal_font_size
            == wanted;
        Button::new(id)
            .ghost()
            .icon(inline_icon(icon))
            .idle(cx, !allowed)
            .on_click(move |_, _, cx| {
                prefs::change(cx, |prefs| prefs.terminal_font_size = wanted);
            })
    };
    h_flex()
        .gap(space::S1)
        .child(step(
            ids::SETTINGS_FONT_SMALLER,
            IconName::Minus,
            -FONT_STEP,
        ))
        .child(
            mono(SharedString::from(format!("{current:.0} px")), cx)
                .id(ids::SETTINGS_FONT_SIZE)
                .w(width::TAG)
                .text_center()
                .test_support(),
        )
        .child(step(ids::SETTINGS_FONT_LARGER, IconName::Plus, FONT_STEP))
}

fn shortcut_rows(window: &Window, cx: &App) -> Vec<Div> {
    let theme = cx.theme();
    shortcuts::commands()
        .into_iter()
        .chain([shortcuts::Command {
            label: "Command palette",
            icon: IconName::Search,
            keywords: &[],
            action: || Box::new(shortcuts::OpenPalette),
        }])
        .filter_map(|command| {
            let action = (command.action)();
            let keys = Kbd::binding_for_action(action.as_ref(), None, window)?;
            Some(
                h_flex()
                    .w_full()
                    .h(size::ROW_LG)
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(command.label)
                    .child(keys),
            )
        })
        .collect()
}

pub fn settings(window: &Window, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let chosen = prefs::current(cx);
    let column = page::column()
        .id(ids::SETTINGS)
        .child(page::title("Settings", None))
        .when_some(prefs::problem(cx), |column, problem| {
            column.child(
                div()
                    .id(ids::SETTINGS_PROBLEM)
                    .type_meta()
                    .text_color(theme.danger)
                    .child(problem)
                    .test_support(),
            )
        })
        .child(section(
            "Appearance",
            [row(
                "Reduce motion",
                motion_hint(chosen.reduce_motion),
                motion_choice(chosen.reduce_motion, cx),
                cx,
            )],
            cx,
        ))
        .child(section(
            "Claude Code",
            [
                row(
                    "Permissions of a new session",
                    "What Claude Code may do without asking. Each session can still choose its own.",
                    choice(
                        ids::SETTINGS_MODE,
                        Fit::Content,
                        chosen.default_mode,
                        &PermissionMode::ALL,
                        PermissionMode::label,
                        |mode, cx| prefs::change(cx, |prefs| prefs.default_mode = mode),
                    ),
                    cx,
                ),
                row(
                    "Model of a new session",
                    "The latest version of the model. Each session can still choose its own.",
                    choice(
                        ids::SETTINGS_MODEL,
                        Fit::Content,
                        chosen.default_model,
                        &ModelChoice::ALL,
                        ModelChoice::label,
                        |model, cx| prefs::change(cx, |prefs| prefs.default_model = model),
                    ),
                    cx,
                ),
                row(
                    "Effort of a new session",
                    "How hard Claude thinks before it acts.",
                    choice(
                        ids::SETTINGS_EFFORT,
                        Fit::Content,
                        chosen.default_effort,
                        &Effort::ALL,
                        Effort::label,
                        |effort, cx| prefs::change(cx, |prefs| prefs.default_effort = effort),
                    ),
                    cx,
                ),
                row(
                    "New sessions orchestrate",
                    "The agent plans, delegates and checks; its subagents write the code.",
                    switch(ids::SETTINGS_ORCHESTRATOR, chosen.orchestrator, |prefs, on| {
                        prefs.orchestrator = on;
                    }),
                    cx,
                ),
                row(
                    "Use Usta's device tools without asking",
                    "Claude Code opens devices, reads screens and reports checks without a permission card. Applies to agents started from now on.",
                    switch(ids::SETTINGS_DEVICE_TOOLS, chosen.allow_device_tools, |prefs, on| {
                        prefs.allow_device_tools = on;
                    }),
                    cx,
                ),
            ],
            cx,
        ))
        .child(section(
            "Terminal",
            [
                row(
                    "Option is Meta",
                    "Option sends Esc sequences, as shells and Claude Code expect. Off: Option types characters.",
                    switch(ids::SETTINGS_OPTION_META, chosen.option_as_meta, |prefs, on| {
                        prefs.option_as_meta = on;
                    }),
                    cx,
                ),
                row("Font size", "", font_size(chosen.terminal_font_size, cx), cx),
            ],
            cx,
        ))
        .child(section(
            "Notifications",
            [row(
                "System notifications",
                "Also tell macOS when a session needs you and you are looking elsewhere.",
                switch(ids::SETTINGS_SYSTEM_NOTES, chosen.system_notifications, |prefs, on| {
                    prefs.system_notifications = on;
                }),
                cx,
            )],
            cx,
        ))
        .child(section("Shortcuts", shortcut_rows(window, cx), cx))
        .test_support();
    div()
        .id(ids::SETTINGS_SCROLL)
        .size_full()
        .bg(theme.background)
        .child(column)
        .overflow_y_scrollbar()
        .into_any_element()
}
