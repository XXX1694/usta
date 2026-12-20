use ade_core::{AgentKind, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ExternalPaths, Focusable, SharedString, TestSupportExt, Window,
    div,
};

use super::SessionView;
use crate::cockpit::SendBlock;
use crate::ids;
use crate::status::agent_name;
use crate::theme::layout;
use crate::tokens::{Type, glow, radius, size, space};
use crate::widgets::lit_primary;

const SEND_HINT: &str = "Send to the agent";
const FOCUS_RING: f32 = 0.6;
const ATTACH_HINT: &str = "Mention files";
const NOT_RUNNING: &str = "The agent is not running";
const NOT_HEARD: &str = "Claude Code has not answered yet: look at the terminal";
const CARD_OPEN: &str = "Answer the card above first";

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
            .px(space::S1)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(SharedString::from(parts.join(" · ")))
            .test_support()
            .into_any_element()
    })
}

pub(super) fn composer(
    view: &SessionView,
    session: &TaskSession,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let focused = view.composer.read(cx).focus_handle(cx).is_focused(window);
    let theme = cx.theme();
    let ring = theme.ring;
    let cockpit = view.cockpit.clone();
    let session_id = session.id;
    let current = session.permission_mode;
    let block = view.cockpit.read(cx).send_block(cx);
    let can_send = block.is_none();
    let hint = |ready: &'static str| match block {
        None => ready,
        Some(SendBlock::NotRunning) => NOT_RUNNING,
        Some(SendBlock::NotHeard) => NOT_HEARD,
        Some(SendBlock::CardOpen) => CARD_OPEN,
    };
    let picks_mode = session.agent == AgentKind::Claude;
    let modes = view.cockpit.read(cx).offered_modes(current);
    let mode_locked = !view.cockpit.read(cx).can_switch_mode(session_id);
    let agent = match &session.model {
        Some(model) => format!("{} · {model}", agent_name(session.agent)),
        None => agent_name(session.agent).to_owned(),
    };
    v_flex()
        .id(ids::COMPOSER)
        .w_full()
        .px(space::S2)
        .pt(space::S2)
        .pb(space::S1)
        .gap(space::S1)
        .rounded(radius::XL)
        .border_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .when(focused, |composer| {
            composer
                .border_color(theme.ring.opacity(FOCUS_RING))
                .shadow(glow(theme.ring))
        })
        .drag_over::<ExternalPaths>(move |style, _, _, _| {
            style.border_color(ring).shadow(glow(ring))
        })
        .child(
            div()
                .w_full()
                .px(space::S1)
                .child(Textarea::new(&view.composer).appearance(false)),
        )
        .child(
            h_flex()
                .gap(space::S1)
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
                    row.child(divider(cx)).child(
                        Button::new(ids::COMPOSER_MODE)
                            .ghost()
                            .small()
                            .label(current.label())
                            .dropdown_caret(true)
                            .disabled(mode_locked)
                            .dropdown_menu(move |menu, _, _| {
                                modes.iter().fold(menu, |menu, mode| {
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
                        .px(space::S1)
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(agent)),
                )
                .child(lit_primary(
                    Button::new(ids::COMPOSER_SEND)
                        .primary()
                        .small()
                        .icon(IconName::ArrowUp)
                        .disabled(!can_send)
                        .tooltip(hint(SEND_HINT))
                        .on_click(cx.listener(|view, _, window, cx| view.send(window, cx))),
                    can_send,
                    cx,
                )),
        )
        .test_support()
        .into_any_element()
}

fn divider(cx: &App) -> Div {
    div()
        .flex_none()
        .w(layout::HAIRLINE)
        .h(size::ICON)
        .bg(cx.theme().border)
}
