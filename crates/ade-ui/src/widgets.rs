use ade_core::{AgentKind, AgentStatus, GateStatus};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable, Size, StyledExt, h_flex, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt, AnyElement, App, Div, ElementId, Hsla, Pixels, SharedString, Svg, div, svg,
};

use crate::embers::{self, embers};
use crate::fill;
use crate::marks::SHELL_ICON;
use crate::motion::ticker;
use crate::status::{Tone, gate_word, status_label};
use crate::tokens::{Type, glow, halo, motion, size, space, width};

const EMBER_HALO: f32 = 1.6;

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
    drawn_mark(agent, status, lit, EMBER_HALO, id.into(), cx)
}

pub fn list_mark(
    agent: AgentKind,
    status: AgentStatus,
    lit: bool,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    drawn_mark(agent, status, lit, 0.0, id.into(), cx)
}

fn drawn_mark(
    agent: AgentKind,
    status: AgentStatus,
    lit: bool,
    glowing: f32,
    id: ElementId,
    cx: &App,
) -> AnyElement {
    let working = status == AgentStatus::Working;
    if agent == AgentKind::Shell {
        return glyph(SHELL_ICON, size::ICON, lit || working, cx).into_any_element();
    }
    let seed = embers::seed(&id);
    let theme = cx.theme();
    if !working {
        let color = if lit {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        return embers(size::ICON, color, None, seed).into_any_element();
    }
    let accent = theme.ring;
    let mark = div()
        .flex_none()
        .rounded_full()
        .when(glowing > 0.0, |mark| mark.shadow(halo(accent, glowing)));
    if cx.reduce_motion() {
        return mark
            .child(embers(size::ICON, accent, None, seed))
            .into_any_element();
    }
    mark.with_animation(id, ticker(motion::EMBERS), move |mark, at| {
        mark.child(embers(size::ICON, accent, Some(at), seed))
    })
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

pub fn empty_state(
    title: impl Into<SharedString>,
    note: Option<SharedString>,
    action: Option<AnyElement>,
    cx: &App,
) -> Div {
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
                .font_medium()
                .child(title.into()),
        )
        .children(note.map(|note| {
            div()
                .w_full()
                .max_w(width::NOTE)
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(note)
        }))
        .children(action.map(|action| div().pt(space::S3).child(action)))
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

pub fn waiting_border(waiting: bool, cx: &App) -> Hsla {
    let theme = cx.theme();
    if waiting {
        fill::waiting_ring(cx)
    } else {
        theme.border
    }
}

pub fn lit_primary(button: Button, enabled: bool, cx: &App) -> Button {
    let accent = cx.theme().primary;
    button.when(enabled, |button| button.shadow(glow(accent)))
}

pub trait Idle: Sized {
    fn idle(self, cx: &App, disabled: bool) -> Self;
    fn idle_solid(self, cx: &App, disabled: bool) -> Self;
}

impl Idle for Button {
    fn idle(self, cx: &App, disabled: bool) -> Self {
        let border = cx.theme().border;
        self.disabled(disabled).when(disabled, |button| {
            button.text_color(fill::idle(cx)).border_color(border)
        })
    }

    fn idle_solid(self, cx: &App, disabled: bool) -> Self {
        let surface = fill::hover(cx);
        self.idle(cx, disabled)
            .when(disabled, |button| button.bg(surface))
    }
}
