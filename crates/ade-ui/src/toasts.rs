use std::rc::Rc;
use std::time::Duration;

use ade_core::SessionId;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, FontWeight, Global, Hsla, SharedString, Stateful,
    TestSupportExt, Window, div,
};

use crate::ids;
use crate::surface::Card as _;
use crate::theme::layout;
use crate::tokens::{Type, size, space, width};
use crate::widgets::row_icon;

const SHOWN: usize = 3;
const KEPT: usize = 12;
const LINGER: Duration = Duration::from_secs(6);
const CLOSE_HINT: &str = "Dismiss";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Warning,
    Error,
}

type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
pub struct Toast {
    key: Option<SharedString>,
    title: Option<SharedString>,
    message: SharedString,
    tone: Tone,
    lingers: bool,
    on_click: Option<OnClick>,
}

impl Toast {
    fn new(tone: Tone, message: impl Into<SharedString>) -> Self {
        Self {
            key: None,
            title: None,
            message: message.into(),
            tone,
            lingers: tone == Tone::Info,
            on_click: None,
        }
    }

    pub fn info(message: impl Into<SharedString>) -> Self {
        Self::new(Tone::Info, message)
    }

    pub fn warning(message: impl Into<SharedString>) -> Self {
        Self::new(Tone::Warning, message)
    }

    pub fn error(message: impl Into<SharedString>) -> Self {
        Self::new(Tone::Error, message)
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn sticky(mut self) -> Self {
        self.lingers = false;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    pub fn message(&self) -> &SharedString {
        &self.message
    }
}

#[derive(Default)]
struct Toasts {
    items: Vec<(u64, Toast)>,
    next: u64,
}

impl Global for Toasts {}

pub fn push(toast: Toast, window: &mut Window, cx: &mut App) {
    let lingers = toast.lingers;
    let toasts = cx.default_global::<Toasts>();
    toasts.next += 1;
    let id = toasts.next;
    if let Some(key) = &toast.key {
        toasts
            .items
            .retain(|(_, kept)| kept.key.as_ref() != Some(key));
    }
    toasts.items.insert(0, (id, toast));
    toasts.items.truncate(KEPT);
    if lingers {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(LINGER).await;
            cx.update(|cx| dismiss(id, cx));
        })
        .detach();
    }
    window.refresh();
}

pub fn dismiss(id: u64, cx: &mut App) {
    drop_where(|kept, _| kept == id, cx);
}

pub fn dismiss_key(key: &str, cx: &mut App) {
    drop_where(|_, toast| toast.key.as_deref() == Some(key), cx);
}

pub fn dismiss_sticky(key: &str, cx: &mut App) {
    drop_where(
        |_, toast| !toast.lingers && toast.key.as_deref() == Some(key),
        cx,
    );
}

pub fn of_session(session: SessionId) -> String {
    format!("session-{session}")
}

fn drop_where(gone: impl Fn(u64, &Toast) -> bool, cx: &mut App) {
    let known = cx
        .try_global::<Toasts>()
        .is_some_and(|toasts| toasts.items.iter().any(|(id, toast)| gone(*id, toast)));
    if known {
        cx.global_mut::<Toasts>()
            .items
            .retain(|(id, toast)| !gone(*id, toast));
        cx.refresh_windows();
    }
}

pub fn shown(cx: &App) -> Vec<Toast> {
    cx.try_global::<Toasts>()
        .map(|toasts| {
            toasts
                .items
                .iter()
                .take(SHOWN)
                .map(|(_, toast)| toast.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn tint(tone: Tone, cx: &App) -> Hsla {
    let theme = cx.theme();
    match tone {
        Tone::Info => theme.muted_foreground,
        Tone::Warning => theme.warning,
        Tone::Error => theme.danger,
    }
}

fn icon(tone: Tone) -> IconName {
    match tone {
        Tone::Info => IconName::Bell,
        Tone::Warning => IconName::TriangleAlert,
        Tone::Error => IconName::CircleX,
    }
}

pub fn card(id: impl Into<ElementId>, toast: &Toast, close: Button, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    h_flex()
        .id(id)
        .w(width::TOAST)
        .items_start()
        .gap(space::S3)
        .card(cx)
        .bg(theme.popover)
        .child(row_icon(icon(toast.tone)).text_color(tint(toast.tone, cx)))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S0_5)
                .children(toast.title.clone().map(|title| {
                    div()
                        .type_body()
                        .font_weight(FontWeight::MEDIUM)
                        .truncate()
                        .child(title)
                }))
                .child(
                    div()
                        .type_meta()
                        .line_clamp(layout::TOAST_LINES)
                        .text_color(if toast.title.is_some() {
                            theme.muted_foreground
                        } else {
                            theme.foreground
                        })
                        .child(toast.message.clone()),
                ),
        )
        .child(close)
}

pub fn layer(at_top: bool, cx: &App) -> Option<AnyElement> {
    let items: Vec<(u64, Toast)> = cx
        .try_global::<Toasts>()?
        .items
        .iter()
        .take(SHOWN)
        .cloned()
        .collect();
    if items.is_empty() {
        return None;
    }
    let cards = items.into_iter().map(|(id, toast)| {
        let close = Button::new(ids::toast_close(id))
            .ghost()
            .icon(IconName::X)
            .tooltip(CLOSE_HINT)
            .on_click(move |_, _, cx| dismiss(id, cx));
        let clicked = toast.on_click.clone();
        card(ids::toast(id), &toast, close, cx)
            .when(clicked.is_some(), |card| card.cursor_pointer())
            .on_click(move |_, window, cx| {
                if let Some(clicked) = &clicked {
                    clicked(window, cx);
                }
                dismiss(id, cx);
            })
            .test_support()
    });
    let column = v_flex()
        .id(ids::TOASTS)
        .absolute()
        .right(space::S4)
        .gap(space::S2)
        .children(cards);
    let column = if at_top {
        column.top(size::HEAD + space::S2)
    } else {
        column.bottom(space::S4).flex_col_reverse()
    };
    Some(column.test_support().into_any_element())
}
