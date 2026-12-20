use ade_core::{AgentKind, AgentStatus, GateStatus};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, Size, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, Hsla, Pixels, SharedString, Svg, div,
    pulsating_between, svg,
};

use crate::marks::agent_icon;
use crate::status::{Tone, gate_word, status_label};
use crate::tokens::{Type, glow, halo, motion, size, space};

const BREATH_LOW: f32 = 0.4;
const BREATH_HALO: f32 = 1.6;
const DOT_REST: f32 = 0.6;
const DOT_STAGGER: f32 = 0.2;
const DOT_LOW: f32 = 0.3;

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
    let accent = cx.theme().ring;
    let mark = div().flex_none().rounded_full().child(icon);
    if cx.reduce_motion() {
        return mark.shadow(halo(accent, 1.0)).into_any_element();
    }
    mark.shadow(halo(accent, BREATH_HALO))
        .with_animation(
            id,
            Animation::new(motion::BREATH)
                .repeat()
                .with_max_fps(motion::FPS)
                .with_easing(pulsating_between(BREATH_LOW, 1.0)),
            |mark, strength| mark.opacity(strength),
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

fn dot_strength(shown: f32, at: usize) -> f32 {
    let phase = (shown - at as f32 * DOT_STAGGER).rem_euclid(1.0);
    DOT_LOW + (1.0 - DOT_LOW) * (1.0 - (phase * 2.0 - 1.0).abs())
}

pub fn thinking(id: impl Into<ElementId>, cx: &App) -> AnyElement {
    let color = cx.theme().muted_foreground;
    let dots = move |shown: Option<f32>| {
        (0..3).map(move |at| {
            div()
                .size(space::S1)
                .rounded_full()
                .bg(color)
                .opacity(shown.map_or(DOT_REST, |shown| dot_strength(shown, at)))
        })
    };
    let row = h_flex().flex_none().gap(space::S1);
    if cx.reduce_motion() {
        return row.children(dots(None)).into_any_element();
    }
    row.with_animation(
        id,
        Animation::new(motion::DOTS)
            .repeat()
            .with_max_fps(motion::FPS),
        move |row, shown| row.children(dots(Some(shown))),
    )
    .into_any_element()
}

const WAITING_RING: f32 = 0.6;

pub fn waiting_border(waiting: bool, cx: &App) -> Hsla {
    let theme = cx.theme();
    if waiting {
        theme.ring.opacity(WAITING_RING)
    } else {
        theme.border
    }
}

pub fn lit_primary(button: Button, enabled: bool, cx: &App) -> Button {
    let accent = cx.theme().primary;
    button.when(enabled, |button| button.shadow(glow(accent)))
}
