use std::time::Duration;

use ade_core::{AgentKind, AgentStatus, GateStatus};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, Size, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, Hsla, Pixels, SharedString, Svg, div,
    pulsating_between, svg,
};

use crate::detail::{DetailLine, LineTone};
use crate::marks::agent_icon;
use crate::status::{Tone, gate_word, status_label};
use crate::tokens::{Type, radius, size, space};

const PULSE: Duration = Duration::from_millis(1_400);
const PULSE_FPS: f32 = 24.;

pub fn row_icon(icon: impl Into<Icon>) -> Icon {
    Icon::new(icon).with_size(Size::Size(size::ICON))
}

pub fn inline_icon(icon: impl Into<Icon>) -> Icon {
    Icon::new(icon).with_size(Size::Size(size::ICON_SM))
}

pub fn dot(color: Hsla) -> Div {
    div().size(size::DOT).flex_none().rounded_full().bg(color)
}

pub fn agent_mark(
    agent: AgentKind,
    status: AgentStatus,
    lit: bool,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    let working = status == AgentStatus::Working;
    let icon = glyph(agent_icon(agent), size::ICON, lit || working, cx);
    if !working {
        return icon.into_any_element();
    }
    icon.with_animation(
        id,
        Animation::new(PULSE)
            .repeat()
            .with_max_fps(PULSE_FPS)
            .with_easing(pulsating_between(0.35, 1.0)),
        |icon, strength| icon.opacity(strength),
    )
    .into_any_element()
}

pub fn status_chip(status: AgentStatus, cx: &App) -> Div {
    let tone = Tone::from(status);
    let label = match tone {
        Tone::Neutral | Tone::Active => cx.theme().muted_foreground,
        other => other.color(cx),
    };
    h_flex()
        .flex_none()
        .gap(space::S1)
        .type_meta()
        .text_color(label)
        .child(dot(tone.color(cx)))
        .child(status_label(status))
}

pub fn gate_dot(status: GateStatus, cx: &App) -> Option<Div> {
    matches!(status, GateStatus::Passed | GateStatus::Failed)
        .then(|| dot(Tone::from(status).color(cx)))
}

pub fn gate_chip(status: GateStatus, cx: &App) -> Option<Div> {
    (status != GateStatus::NotRun).then(|| {
        h_flex()
            .flex_none()
            .gap(space::S1)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(dot(Tone::from(status).color(cx)))
            .child(SharedString::from(format!("Checks {}", gate_word(status))))
    })
}

pub fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p(space::S6)
        .text_center()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

pub fn section_label(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_caption()
        .font_medium()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

pub fn mono(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .font_family(theme.mono_font_family.clone())
        .type_code()
        .child(text.into())
}

pub fn diff_stat(added: u32, removed: u32, colored: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let (plus, minus) = if colored {
        (theme.success, theme.danger)
    } else {
        (theme.muted_foreground, theme.muted_foreground)
    };
    h_flex()
        .gap(space::S1)
        .flex_none()
        .font_family(theme.mono_font_family.clone())
        .type_code()
        .when(added > 0, |stat| {
            stat.child(
                div()
                    .text_color(plus)
                    .child(SharedString::from(format!("+{added}"))),
            )
        })
        .when(removed > 0, |stat| {
            stat.child(
                div()
                    .text_color(minus)
                    .child(SharedString::from(format!("−{removed}"))),
            )
        })
}

pub fn code_block(lines: &[DetailLine], cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .min_w_0()
        .px(space::S2)
        .py(space::S2)
        .rounded(radius::MD)
        .bg(theme.muted)
        .font_family(theme.mono_font_family.clone())
        .type_code()
        .children(lines.iter().map(|line| {
            let color = match line.tone {
                LineTone::Plain => theme.foreground,
                LineTone::Quiet => theme.muted_foreground,
                LineTone::Added => theme.success,
                LineTone::Removed => theme.danger,
            };
            let text = if line.text.is_empty() {
                SharedString::from(" ")
            } else {
                SharedString::from(line.text.clone())
            };
            div().w_full().text_color(color).child(text)
        }))
}

pub fn paragraphs(text: &str) -> Div {
    v_flex().w_full().gap(space::S1).children(
        text.lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| div().w_full().child(SharedString::from(line.to_owned()))),
    )
}

pub const ROW_GROUP: &str = "row";

pub fn glyph(icon: IconName, size: Pixels, lit: bool, cx: &App) -> Svg {
    let theme = cx.theme();
    let bright = theme.foreground;
    svg()
        .path(icon.path())
        .size(size)
        .flex_none()
        .text_color(if lit { bright } else { theme.muted_foreground })
        .group_hover(ROW_GROUP, move |style| style.text_color(bright))
}
