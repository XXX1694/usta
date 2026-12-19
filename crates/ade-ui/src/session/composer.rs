use ade_core::{AgentKind, PermissionMode, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use crate::ids;
use crate::status::agent_name;

const SEND_HINT: &str = "Send to the agent";
const ATTACH_HINT: &str = "Mention files";
const NOT_RUNNING: &str = "The agent is not running";

pub(super) fn usage_line(session: &TaskSession, cx: &App) -> Option<AnyElement> {
    let mut parts = Vec::new();
    if let Some(context) = session.context {
        parts.push(format!("Context {}%", context.percent()));
    }
    if let Some(plan) = session.plan {
        parts.push(format!("5h {}%", plan.five_hour_percent));
        parts.push(format!("Week {}%", plan.weekly_percent));
    }
    (!parts.is_empty()).then(|| {
        h_flex()
            .id(ids::USAGE_LINE)
            .justify_end()
            .px_1p5()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(SharedString::from(parts.join(" · ")))
            .test_support()
            .into_any_element()
    })
}

pub(super) fn composer(
    view: &SessionView,
    session: &TaskSession,
    cx: &Context<SessionView>,
) -> AnyElement {
    let theme = cx.theme();
    let cockpit = view.cockpit.clone();
    let session_id = session.id;
    let current = session.permission_mode;
    let can_send = view.cockpit.read(cx).can_send(cx);
    let hint = |ready: &'static str| if can_send { ready } else { NOT_RUNNING };
    let picks_mode = session.agent == AgentKind::Claude;
    let agent = match &session.model {
        Some(model) => format!("{} · {model}", agent_name(session.agent)),
        None => agent_name(session.agent).to_owned(),
    };
    v_flex()
        .id(ids::COMPOSER)
        .w_full()
        .px_2()
        .pt_2()
        .pb_1p5()
        .gap_1()
        .rounded_xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .child(
            div()
                .w_full()
                .px_1()
                .child(Textarea::new(&view.composer).appearance(false)),
        )
        .child(
            h_flex()
                .gap_1()
                .child(
                    Button::new(ids::COMPOSER_ATTACH)
                        .ghost()
                        .small()
                        .icon(IconName::Paperclip)
                        .disabled(!can_send)
                        .tooltip(hint(ATTACH_HINT))
                        .on_click(cx.listener(|view, _, window, cx| view.attach(window, cx))),
                )
                .when(picks_mode, |row| {
                    row.child(
                        Button::new(ids::COMPOSER_MODE)
                            .ghost()
                            .small()
                            .label(current.label())
                            .dropdown_caret(true)
                            .dropdown_menu(move |menu, _, _| {
                                PermissionMode::ALL.iter().fold(menu, |menu, mode| {
                                    let cockpit = cockpit.clone();
                                    let mode = *mode;
                                    menu.item(
                                        PopupMenuItem::new(mode.label())
                                            .checked(mode == current)
                                            .on_click(move |_, _, cx| {
                                                cockpit.update(cx, |cockpit, cx| {
                                                    cockpit.switch_mode(session_id, mode, cx);
                                                });
                                            }),
                                    )
                                })
                            }),
                    )
                })
                .child(div().flex_1())
                .child(
                    div()
                        .px_1()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(agent)),
                )
                .child(
                    Button::new(ids::COMPOSER_SEND)
                        .primary()
                        .small()
                        .icon(IconName::ArrowUp)
                        .disabled(!can_send)
                        .tooltip(hint(SEND_HINT))
                        .on_click(cx.listener(|view, _, window, cx| view.send(window, cx))),
                ),
        )
        .test_support()
        .into_any_element()
}
