use ade_core::{AgentKind, AgentStatus, GateStatus, Toil};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable, Size, StyledExt, h_flex, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, Hsla, Pixels, SharedString, Svg, div, svg};

use crate::berkut::{self, Ink, Mood, berkut};
use crate::fill;
use crate::marks::SHELL_ICON;
use crate::pulse::in_time;
use crate::status::{Tone, gate_word, status_label};
use crate::tokens::{Type, mix, motion, size, space, width};

pub fn row_icon(icon: impl Into<Icon>) -> Icon {
    Icon::new(icon).with_size(Size::Size(size::ICON))
}

pub fn inline_icon(icon: impl Into<Icon>) -> Icon {
    Icon::new(icon).with_size(Size::Size(size::ICON_SM))
}

pub fn dot(color: Hsla) -> Div {
    div().size(size::DOT).flex_none().rounded_full().bg(color)
}

const SPARK_TINT: f32 = 0.12;

fn ink(body: Hsla, cx: &App) -> Ink {
    let theme = cx.theme();
    Ink {
        body,
        spark: mix(theme.foreground, theme.ring, SPARK_TINT),
        glow: theme.success,
    }
}

pub fn brand_mark(side: Pixels, cx: &App) -> AnyElement {
    berkut(side, ink(cx.theme().ring, cx), Mood::Still).into_any_element()
}

pub fn maker_mark(side: Pixels, share: f32, cx: &App) -> AnyElement {
    let quiet = fill::idle(cx).opacity(share);
    berkut(side, ink(quiet, cx), Mood::Still).into_any_element()
}

pub fn agent_mark(
    agent: AgentKind,
    status: AgentStatus,
    lit: bool,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    list_mark(agent, status, Toil::Thinks, lit, id, cx)
}

pub fn list_mark(
    agent: AgentKind,
    status: AgentStatus,
    toil: Toil,
    lit: bool,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    let working = status == AgentStatus::Working;
    if working {
        return toiling_mark(agent, toil, size::ICON, id, cx);
    }
    if agent == AgentKind::Shell {
        return glyph(SHELL_ICON, size::ICON, lit, cx).into_any_element();
    }
    let color = if lit {
        cx.theme().foreground
    } else {
        cx.theme().muted_foreground
    };
    berkut(size::ICON, ink(color, cx), Mood::Still).into_any_element()
}

pub fn toiling_mark(
    agent: AgentKind,
    toil: Toil,
    side: Pixels,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    if agent == AgentKind::Shell {
        return glyph(SHELL_ICON, size::ICON, true, cx).into_any_element();
    }
    let id = id.into();
    let phase = berkut::phase(&id);
    let ink = ink(cx.theme().ring, cx);
    if cx.reduce_motion() {
        return berkut(side, ink, Mood::Still).into_any_element();
    }
    in_time(motion::MARK, move |at| {
        let mood = Mood::At(toil, (at + phase).fract());
        berkut(side, ink, mood).into_any_element()
    })
    .into_any_element()
}

pub fn still_mark(agent: AgentKind, status: AgentStatus, proud: f32, cx: &App) -> AnyElement {
    if agent == AgentKind::Shell {
        return glyph(SHELL_ICON, size::ICON, true, cx).into_any_element();
    }
    let theme = cx.theme();
    let (color, mood) = match status {
        AgentStatus::Working => (theme.ring, Mood::Still),
        AgentStatus::NeedsYou => (fill::waiting(cx), Mood::Still),
        AgentStatus::ReadyForReview => (theme.ring, Mood::Proud(proud)),
        _ => (theme.muted_foreground, Mood::Still),
    };
    berkut(size::ICON, ink(color, cx), mood).into_any_element()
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
        .when(tone != Tone::Active, |chip| chip.child(dot(tone.color(cx))))
        .child(status_label(status))
}

pub fn gate_chip(status: GateStatus, worded: bool, cx: &App) -> Option<Div> {
    (status != GateStatus::NotRun).then(|| {
        h_flex()
            .flex_none()
            .gap(space::S1)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(dot(Tone::from(status).color(cx)))
            .when(worded, |chip| {
                chip.child(SharedString::from(gate_label(status)))
            })
    })
}

pub fn gate_label(status: GateStatus) -> String {
    format!("Checks {}", gate_word(status))
}

pub fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p(space::S6)
        .child(
            div()
                .w_full()
                .min_w_0()
                .max_w(width::NOTE)
                .text_center()
                .text_color(cx.theme().muted_foreground)
                .child(text.into()),
        )
}

pub fn empty_state(title: impl Into<SharedString>, action: Option<AnyElement>, cx: &App) -> Div {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .p(space::S6)
        .gap(space::S1)
        .text_center()
        .child(
            div()
                .w_full()
                .max_w(width::NOTE)
                .text_color(cx.theme().muted_foreground)
                .child(title.into()),
        )
        .children(action.map(|action| div().pt(space::S2).child(action)))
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

fn figure(count: u32, exact: bool) -> String {
    if exact {
        count.to_string()
    } else {
        crate::format::tokens(u64::from(count))
    }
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
                    .child(SharedString::from(format!("+{}", figure(added, colored)))),
            )
        })
        .when(removed > 0, |stat| {
            stat.child(
                div()
                    .text_color(minus)
                    .child(SharedString::from(format!("−{}", figure(removed, colored)))),
            )
        })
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

pub fn waiting_border(waiting: bool, cx: &App) -> Hsla {
    let theme = cx.theme();
    if waiting {
        fill::waiting_ring(cx)
    } else {
        theme.border
    }
}

pub trait Idle: Sized {
    fn idle(self, cx: &App, disabled: bool) -> Self;
}

impl Idle for Button {
    fn idle(self, cx: &App, disabled: bool) -> Self {
        let border = cx.theme().border;
        self.disabled(disabled).when(disabled, |button| {
            button.text_color(fill::off()).border_color(border)
        })
    }
}
