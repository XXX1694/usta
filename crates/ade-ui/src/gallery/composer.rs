use ade_core::{ContextUsage, Effort};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, SharedString, div};

use crate::session::composer::{goal_cancel, goal_strip, shell, start_goal, stop_button};
use crate::session::controls::command_row;
use crate::session::effort_face::{face, notches};
use crate::session::goal_card;
use crate::session::queue::{queue_list, queue_row};
use crate::session::slash::{COMMANDS, Pick, Scale, effort_command, picks};
use crate::session::slash_list;
use crate::session::usage::context_bar;
use crate::session::{jump_button, lifted};
use crate::surface::Card as _;
use crate::toasts::{Toast, card as toast_card};
use crate::tokens::{Type, size, space, width};
use crate::widgets::{Idle as _, glyph, lit_primary};

const GOAL_SAMPLE: &str = "Every test in crates/ade-ui passes and the composer fits a 1040 px window without cutting a label.";
const PLACEHOLDER: &str = "Describe what done means…";

fn gallery_id(part: &str, name: impl std::fmt::Display) -> ElementId {
    ElementId::Name(SharedString::from(format!("gallery-{part}-{name}")))
}

fn labelled(label: impl Into<SharedString>, sample: impl IntoElement, cx: &App) -> Div {
    v_flex().items_start().gap(space::S2).child(sample).child(
        div()
            .type_caption()
            .text_color(cx.theme().muted_foreground)
            .child(label.into()),
    )
}

fn popover(content: impl IntoElement, cx: &App) -> Div {
    let theme = cx.theme();
    div().card(cx).bg(theme.popover).child(content)
}

fn chips(cx: &App) -> Div {
    h_flex().flex_wrap().gap(space::S6).children(
        Effort::ALL
            .iter()
            .map(|effort| {
                let chip = h_flex()
                    .gap(space::S2)
                    .type_meta()
                    .child(notches(
                        Some(Scale::FULL.position(*effort)),
                        Scale::FULL,
                        cx,
                    ))
                    .child(effort.label());
                labelled(effort_command(*effort), chip, cx)
            })
            .chain([
                labelled("not chosen yet", notches(None, Scale::FULL, cx), cx),
                labelled(
                    "without xhigh",
                    notches(Some(2.0), Scale::WITHOUT_XHIGH, cx),
                    cx,
                ),
            ]),
    )
}

const MENTION: &str = "Mention files…";
const COMMANDS_TITLE: &str = "Commands";

pub fn effort(cx: &App) -> AnyElement {
    v_flex()
        .gap(space::S6)
        .child(chips(cx))
        .child(
            h_flex()
                .flex_wrap()
                .items_start()
                .gap(space::S6)
                .child(labelled(
                    "applied",
                    popover(
                        face(Some(2.0), false, Some("Opus"), None, Scale::FULL, cx),
                        cx,
                    ),
                    cx,
                ))
                .child(labelled(
                    "arrows · not applied yet",
                    popover(
                        face(Some(3.0), true, Some("Opus"), None, Scale::FULL, cx),
                        cx,
                    ),
                    cx,
                ))
                .child(labelled(
                    "Opus 4.6 · no xhigh",
                    popover(
                        face(
                            Some(3.0),
                            false,
                            Some("Opus"),
                            None,
                            Scale::WITHOUT_XHIGH,
                            cx,
                        ),
                        cx,
                    ),
                    cx,
                ))
                .child(labelled(
                    "level not known",
                    popover(face(None, false, Some("Opus"), None, Scale::FULL, cx), cx),
                    cx,
                )),
        )
        .into_any_element()
}

pub fn commands(cx: &App) -> AnyElement {
    let all = picks("/");
    let rows = all
        .iter()
        .enumerate()
        .map(|(index, pick)| slash_list::row(*pick, index == 1, true, cx));
    let filtered = picks("/rev");
    let narrowed = filtered
        .iter()
        .enumerate()
        .map(|(index, pick)| slash_list::row(*pick, index == 0, false, cx));
    let theme = cx.theme();
    let menu = v_flex()
        .w(width::POPOVER)
        .gap(space::S1)
        .child(
            h_flex()
                .px(space::S2)
                .py(space::S1)
                .gap(space::S2)
                .type_body()
                .child(glyph(IconName::Paperclip, size::ICON, true, cx))
                .child(MENTION),
        )
        .child(
            div()
                .mt(space::S1)
                .pt(space::S2)
                .px(space::S2)
                .border_t_1()
                .border_color(theme.border)
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(COMMANDS_TITLE),
        )
        .children(COMMANDS.into_iter().map(|command| {
            div()
                .px(space::S2)
                .py(space::S1)
                .type_body()
                .child(command_row(command, cx))
        }))
        .child(slash_list::row(Pick::Clear, false, true, cx));
    h_flex()
        .flex_wrap()
        .items_start()
        .gap(space::S6)
        .child(labelled(
            "typed /",
            div()
                .w(width::COMPOSER_TIGHT)
                .child(slash_list::panel(rows, cx)),
            cx,
        ))
        .child(labelled(
            "typed /rev",
            div()
                .w(width::COMPOSER_TIGHT)
                .child(slash_list::panel(narrowed, cx)),
            cx,
        ))
        .child(labelled("the + menu", popover(menu, cx), cx))
        .into_any_element()
}

pub fn goal(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let composer = shell(false, true, cx)
        .w(width::COMPOSER_ROOMY)
        .child(goal_strip(goal_cancel(), cx))
        .child(
            div()
                .px(space::S1)
                .type_body()
                .text_color(theme.muted_foreground)
                .child(PLACEHOLDER),
        )
        .child(
            h_flex()
                .gap(space::S1)
                .child(
                    Button::new(gallery_id("goal", "plus"))
                        .ghost()
                        .icon(IconName::Plus),
                )
                .child(div().flex_1())
                .child(start_goal().idle_solid(cx, true)),
        );
    let actions = |name: &str| {
        [
            Button::new(gallery_id("goal-status", name))
                .ghost()
                .icon(IconName::Info)
                .label("Status"),
            Button::new(gallery_id("goal-stop", name))
                .outline()
                .icon(IconName::CircleX)
                .label("Stop"),
        ]
    };
    let written = shell(true, true, cx)
        .w(width::COMPOSER_ROOMY)
        .child(goal_strip(goal_cancel(), cx))
        .child(div().px(space::S1).type_body().child(GOAL_SAMPLE))
        .child(
            h_flex()
                .gap(space::S1)
                .child(
                    Button::new(gallery_id("goal", "plus-written"))
                        .ghost()
                        .icon(IconName::Plus),
                )
                .child(div().flex_1())
                .child(lit_primary(start_goal(), true, cx)),
        );
    v_flex()
        .gap(space::S6)
        .child(labelled("goal mode · empty", composer, cx))
        .child(labelled("goal mode · written", written, cx))
        .child(labelled(
            "goal card · active",
            div().w(width::COMPOSER_ROOMY).child(goal_card::face(
                GOAL_SAMPLE,
                "12 min",
                actions("active"),
                cx,
            )),
            cx,
        ))
        .into_any_element()
}

pub fn toasts(cx: &App) -> AnyElement {
    let samples = [
        Toast::warning("Allow Bash: flutter test").title("Biometric unlock on the sign-in screen"),
        Toast::info("Ready for review").title("Invoice table: sticky header"),
        Toast::error("Nothing will be saved: the store is locked"),
    ];
    v_flex()
        .gap(space::S2)
        .children(samples.iter().enumerate().map(|(index, toast)| {
            let close = Button::new(gallery_id("toast-close", index))
                .ghost()
                .icon(IconName::X);
            toast_card(gallery_id("toast", index), toast, close, cx)
        }))
        .into_any_element()
}

pub fn context(cx: &App) -> AnyElement {
    let bar = |used: u64, full: bool| {
        context_bar(
            ContextUsage {
                used_tokens: used,
                window_tokens: 200_000,
            },
            full,
            true,
            None,
            cx,
        )
        .type_meta()
        .text_color(cx.theme().muted_foreground)
    };
    h_flex()
        .flex_wrap()
        .gap(space::S6)
        .child(labelled("calm", bar(28_400, false), cx))
        .child(labelled(
            "from 70 %, with Compact beside it",
            bar(151_000, true),
            cx,
        ))
        .child(labelled(
            "in a tight composer, plan usage in the tooltip",
            context_bar(
                ContextUsage {
                    used_tokens: 28_400,
                    window_tokens: 200_000,
                },
                false,
                false,
                Some("5h 41% · Week 18%".to_owned()),
                cx,
            )
            .type_meta()
            .text_color(cx.theme().muted_foreground),
            cx,
        ))
        .into_any_element()
}

fn queued_samples(state: &str, cx: &App) -> Vec<AnyElement> {
    [
        "Then add a test for the empty cart",
        "Run the checks again and push",
    ]
    .into_iter()
    .map(|text| {
        let name = format!("{state}-{text}");
        queue_row(
            gallery_id("queued", &name),
            text,
            Button::new(gallery_id("queued-remove", &name)),
            cx,
        )
        .into_any_element()
    })
    .collect()
}

pub fn queue(cx: &App) -> AnyElement {
    let send_now = Button::new(gallery_id("queued-send", "waiting"));
    let buttons = h_flex()
        .gap(space::S1)
        .child(stop_button())
        .child(
            Button::new(gallery_id("send", "working"))
                .primary()
                .icon(IconName::ArrowUp),
        )
        .child(lifted(jump_button(), cx));
    v_flex()
        .w(width::COMPOSER_ROOMY)
        .gap(space::S6)
        .child(queue_list(queued_samples("working", cx), None, cx))
        .child(queue_list(
            queued_samples("waiting", cx),
            Some(send_now),
            cx,
        ))
        .child(labelled(
            "Stop beside Send while the agent works · Jump to the latest",
            buttons,
            cx,
        ))
        .into_any_element()
}
