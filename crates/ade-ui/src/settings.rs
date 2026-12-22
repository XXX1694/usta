use ade_core::{Effort, ModelChoice, PermissionMode, Prefs};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, SharedString, Stateful, TestSupportExt, Window, div,
};

use crate::choice::{Fit, choice};
use crate::ids;
use crate::key_caps::key_caps;
use crate::page;
use crate::prefs;
use crate::shortcuts::{self, Command};
use crate::tokens::{Type, size, space, width};
use crate::widgets::{Idle as _, inline_icon, mono};

const FONT_STEP: f32 = 1.;
const FOLLOW_SYSTEM: &str = "Use macOS setting";
const SMALLER: &str = "Smaller text";
const LARGER: &str = "Larger text";

fn switch(
    id: &'static str,
    on: bool,
    set: impl Fn(&mut Prefs, bool) + 'static,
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
        None => "Stops the animations. Follows macOS until you change it here",
        Some(_) => "Stops the animations. Chosen here, not by macOS",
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
            .tooltip(name)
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
        h_flex()
            .flex_1()
            .min_w_0()
            .h(size::ROW_LG)
            .px(space::CARD)
            .gap(space::S3)
            .child(div().flex_1().min_w_0().truncate().child(command.label))
            .child(caps),
    )
}

fn shortcut_rows(window: &Window, cx: &App) -> Vec<Stateful<Div>> {
    let palette = Command {
        label: "Command palette",
        icon: IconName::Search,
        keywords: &[],
        action: || Box::new(shortcuts::OpenPalette),
    };
    let line = cx.theme().border;
    let mut left: Vec<Div> = [palette]
        .iter()
        .chain(&shortcuts::commands())
        .filter_map(|command| shortcut(command, window, cx))
        .collect();
    let mut right = left.split_off(left.len().div_ceil(2)).into_iter();
    left.into_iter()
        .enumerate()
        .map(|(at, half)| {
            let other = right
                .next()
                .unwrap_or_else(|| div().flex_1().h(size::ROW_LG));
            h_flex()
                .id(ids::shortcut_row(at))
                .w_full()
                .child(half)
                .child(other.border_l_1().border_color(line))
        })
        .collect()
}

fn new_sessions(chosen: &Prefs, cx: &App) -> Div {
    page::block(
        "New sessions",
        [
            page::setting(
                "Model",
                "Always the latest version of it",
                choice(
                    ids::SETTINGS_MODEL,
                    Fit::Column,
                    chosen.default_model,
                    &ModelChoice::ALL,
                    ModelChoice::label,
                    |model, cx| prefs::change(cx, |prefs| prefs.default_model = model),
                ),
                cx,
            ),
            page::setting(
                "Effort",
                "How long Claude thinks before it acts",
                choice(
                    ids::SETTINGS_EFFORT,
                    Fit::Column,
                    chosen.default_effort,
                    &Effort::ALL,
                    Effort::label,
                    |effort, cx| prefs::change(cx, |prefs| prefs.default_effort = effort),
                ),
                cx,
            ),
            page::setting(
                "Permissions",
                "What Claude Code may do without asking you",
                choice(
                    ids::SETTINGS_MODE,
                    Fit::Column,
                    chosen.default_mode,
                    &PermissionMode::ALL,
                    PermissionMode::label,
                    |mode, cx| prefs::change(cx, |prefs| prefs.default_mode = mode),
                ),
                cx,
            ),
            page::setting(
                "Orchestrator",
                "Plans and delegates; subagents write the code",
                switch(
                    ids::SETTINGS_ORCHESTRATOR,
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

fn claude_code(chosen: &Prefs, cx: &App) -> Div {
    page::block(
        "Claude Code",
        [page::setting(
            "Device tools without asking",
            "Opens devices, reads screens and reports checks. For agents started from now on",
            switch(
                ids::SETTINGS_DEVICE_TOOLS,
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

fn terminal(chosen: &Prefs, cx: &App) -> Div {
    page::block(
        "Terminal",
        [
            page::setting(
                "Font size",
                "",
                font_size(chosen.terminal_font_size, cx),
                cx,
            ),
            page::setting(
                "Option as Meta",
                "Sends Esc sequences, as shells expect. Off: Option types characters",
                switch(
                    ids::SETTINGS_OPTION_META,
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

fn attention(chosen: &Prefs, cx: &App) -> Div {
    page::block(
        "Notifications and motion",
        [
            page::setting(
                "System notifications",
                "Tell macOS when a session needs you and you are looking elsewhere",
                switch(
                    ids::SETTINGS_SYSTEM_NOTES,
                    chosen.system_notifications,
                    |prefs, on| {
                        prefs.system_notifications = on;
                    },
                ),
                cx,
            ),
            page::setting(
                "Reduce motion",
                motion_hint(chosen.reduce_motion),
                motion_choice(chosen.reduce_motion, cx),
                cx,
            ),
        ],
        cx,
    )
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
        .child(new_sessions(&chosen, cx))
        .child(claude_code(&chosen, cx))
        .child(terminal(&chosen, cx))
        .child(attention(&chosen, cx))
        .child(page::block("Shortcuts", shortcut_rows(window, cx), cx))
        .test_support();
    div()
        .id(ids::SETTINGS_SCROLL)
        .size_full()
        .bg(theme.background)
        .child(column)
        .overflow_y_scrollbar()
        .into_any_element()
}
