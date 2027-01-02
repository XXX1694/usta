use ade_core::{AgentKind, AgentStatus, Toil};
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Disableable, Icon, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, Hsla, Pixels, SharedString, Svg, div, svg};

use crate::berkut::{self, Ink, Mood, Shown, berkut};
use crate::fill;
use crate::look::ActiveLook as _;
use crate::marks::SHELL_ICON;
use crate::pulse::in_time;
use crate::tokens::scale::Size;
use crate::tokens::{Type, mix, motion, share, size, space, width};

pub fn row_icon(icon: impl Into<Icon>) -> Icon {
    Icon::new(icon).size(size::ICON)
}

pub fn inline_icon(icon: impl Into<Icon>) -> Icon {
    Icon::new(icon).size(size::ICON_SM)
}

pub fn dot(color: Hsla) -> Div {
    div().size(size::DOT).flex_none().rounded_full().bg(color)
}

fn ink(body: Hsla, cx: &App) -> Ink {
    let theme = cx.theme();
    Ink {
        body,
        spark: mix(theme.foreground, theme.ring, share::SPARK),
        glow: theme.success,
        is_dense: false,
    }
}

pub fn brand_mark(side: Pixels, cx: &App) -> AnyElement {
    berkut(side, ink(cx.theme().ring, cx), Mood::Still).into_any_element()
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
        return toiling_mark(agent, toil, size::ICON.px(), id, cx);
    }
    if agent == AgentKind::Shell {
        return glyph(SHELL_ICON, size::ICON.px(), lit, cx).into_any_element();
    }
    let color = if lit {
        cx.theme().foreground
    } else {
        cx.theme().muted_foreground
    };
    berkut(size::ICON.px(), ink(color, cx), Mood::Still).into_any_element()
}

pub fn toiling_mark(
    agent: AgentKind,
    toil: Toil,
    side: Pixels,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    living_mark(agent, Shown::of(toil), side, id, cx)
}

pub fn living_mark(
    agent: AgentKind,
    shown: Shown,
    side: Pixels,
    id: impl Into<ElementId>,
    cx: &App,
) -> AnyElement {
    if agent == AgentKind::Shell {
        return glyph(SHELL_ICON, size::ICON.px(), true, cx).into_any_element();
    }
    let id = id.into();
    let phase = berkut::phase(&id);
    let ink = ink(cx.theme().ring, cx);
    let Shown { toil, seen, done } = shown;
    let ink = match toil {
        Toil::Thinks | Toil::Waits if !cx.look().is_dark => Ink {
            body: fill::idle(cx),
            spark: cx.look().accent.mark,
            is_dense: true,
            ..ink
        },
        _ => ink,
    };
    if cx.reduce_motion() {
        return berkut(side, ink, Mood::at_rest(toil, done)).into_any_element();
    }
    in_time(motion::MARK, move |at| {
        let mood = Mood::at_work(toil, done, (at + phase).fract());
        let mark = div().flex_none().opacity(seen);
        mark.child(berkut(side, ink, mood)).into_any_element()
    })
    .into_any_element()
}

pub fn waiting_mark(agent: AgentKind, side: Pixels, lid: f32, cx: &App) -> AnyElement {
    if agent == AgentKind::Shell {
        return glyph(SHELL_ICON, side, true, cx).into_any_element();
    }
    berkut(side, ink(fill::waiting(cx), cx), Mood::Asks { lid }).into_any_element()
}

pub fn still_mark(agent: AgentKind, status: AgentStatus, proud: f32, cx: &App) -> AnyElement {
    if agent == AgentKind::Shell {
        return glyph(SHELL_ICON, size::ICON.px(), true, cx).into_any_element();
    }
    let theme = cx.theme();
    let (color, mood) = match status {
        AgentStatus::Working => (theme.ring, Mood::Still),
        AgentStatus::NeedsYou => (fill::waiting(cx), Mood::Asks { lid: 0.0 }),
        AgentStatus::ReadyForReview => (theme.ring, Mood::Proud(proud)),
        _ => (theme.muted_foreground, Mood::Still),
    };
    berkut(size::ICON.px(), ink(color, cx), mood).into_any_element()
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

pub fn as_many_as_fit(line: Size) -> Div {
    h_flex().min_w_0().h(line).flex_wrap().overflow_hidden()
}

pub fn mono(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .font_family(theme.mono_font_family.clone())
        .type_code()
        .child(text.into())
}

pub fn plain(text: SharedString) -> impl IntoElement + use<> {
    text.clone().test_text(text)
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

pub trait Idle: Sized {
    fn idle(self, cx: &App, disabled: bool) -> Self;
}

impl Idle for Button {
    fn idle(self, cx: &App, disabled: bool) -> Self {
        let border = cx.theme().border;
        self.disabled(disabled).when(disabled, |button| {
            button.text_color(fill::off(cx)).border_color(border)
        })
    }
}
