mod stack;

use std::rc::Rc;
use std::time::Duration;

use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, FontWeight, Hsla, Pixels, SharedString, Stateful,
    TestSupportExt, ViewElement, Window, div,
};

use self::stack::{Item, Stack};
use crate::ids;
use crate::motion::{Reveal, entering, now};
use crate::surface::Card as _;
use crate::theme::layout;
use crate::tokens::motion::LEAVES;
use crate::tokens::waits;
use crate::tokens::{Type, size, space, width};
use crate::widgets::row_icon;

pub(crate) use crate::tokens::waits::SESSION_NOTE;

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
    leaves_after: Option<Duration>,
    asks: bool,
    on_click: Option<OnClick>,
}

impl Toast {
    fn new(tone: Tone, message: impl Into<SharedString>) -> Self {
        Self {
            key: None,
            title: None,
            message: message.into(),
            tone,
            leaves_after: (tone == Tone::Info).then_some(waits::TOAST_PASSES),
            asks: false,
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

    pub fn stays(mut self, how_long: Duration) -> Self {
        self.leaves_after = Some(how_long);
        self
    }

    pub fn about_session(mut self, session: SessionId, asks: bool) -> Self {
        self.key = Some(of_session(session).into());
        self.leaves_after = Some(SESSION_NOTE);
        self.asks = asks;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    pub fn heading(&self) -> Option<&SharedString> {
        self.title.as_ref()
    }

    pub fn message(&self) -> &SharedString {
        &self.message
    }
}

pub fn push(toast: Toast, window: &mut Window, cx: &mut App) {
    let leaves_after = toast.leaves_after;
    let now = now(cx);
    let id = cx.default_global::<Stack>().push(toast, now);
    if let Some(after) = leaves_after {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(after).await;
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

pub fn dismiss_question(session: SessionId, cx: &mut App) {
    let key = of_session(session);
    drop_where(
        |_, toast| toast.asks && toast.key.as_deref() == Some(key.as_str()),
        cx,
    );
}

pub fn clear(cx: &mut App) {
    drop_where(|_, _| true, cx);
}

pub fn of_session(session: SessionId) -> String {
    format!("session-{session}")
}

fn drop_where(gone: impl Fn(u64, &Toast) -> bool, cx: &mut App) {
    let now = now(cx);
    if cx.try_global::<Stack>().is_none() || !cx.global_mut::<Stack>().dismiss(gone, now) {
        return;
    }
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(LEAVES).await;
        cx.update(|cx| {
            cx.global_mut::<Stack>().sweep(now + LEAVES);
            cx.refresh_windows();
        });
    })
    .detach();
}

pub fn shown(cx: &App) -> Vec<Toast> {
    let stack = cx.try_global::<Stack>();
    let shown = stack.into_iter().flat_map(Stack::shown);
    shown.map(|item| item.toast.clone()).collect()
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
        .max_w_full()
        .block_mouse_except_scroll()
        .items_start()
        .gap(space::S2)
        .card(cx)
        .py(space::S3)
        .border_color(theme.border)
        .bg(theme.popover)
        .child(
            h_flex()
                .flex_none()
                .h(size::TITLE_LINE)
                .child(row_icon(icon(toast.tone)).text_color(tint(toast.tone, cx))),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .children(toast.title.clone().map(|title| {
                    div()
                        .type_body()
                        .font_weight(FontWeight::MEDIUM)
                        .truncate()
                        .child(title)
                }))
                .child(
                    message(toast.title.is_some(), cx)
                        .text_ellipsis()
                        .line_clamp(layout::TOAST_LINES)
                        .child(toast.message.clone()),
                ),
        )
        .child(
            h_flex()
                .flex_none()
                .h(size::TITLE_LINE)
                .mr(-space::ICON_EDGE)
                .child(close),
        )
}

fn message(titled: bool, cx: &App) -> Div {
    if titled {
        div().type_meta().text_color(cx.theme().muted_foreground)
    } else {
        div().type_body()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
}

struct Layer(Vec<Item>, Side);

impl IntoElement for Layer {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }
}

pub(crate) fn at_the_foot_of(page: impl IntoElement, covered: Pixels, cx: &App) -> Div {
    let beside = |toasts| {
        let room = div().absolute().inset_0().right(covered);
        room.child(toasts)
    };
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(page)
        .children(layer(Side::Bottom, cx).map(beside))
}

pub fn layer(side: Side, cx: &App) -> Option<AnyElement> {
    let drawn = cx.try_global::<Stack>()?.drawn();
    (!drawn.is_empty()).then(|| Layer(drawn, side).into_any_element())
}

fn standing(id: u64, toast: &Toast, cx: &App) -> impl IntoElement + use<> {
    let close = Button::new(ids::toast_close(id))
        .ghost()
        .icon(IconName::X)
        .tooltip(say::window::dismiss())
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            dismiss(id, cx);
        });
    let clicked = toast.on_click.clone();
    let shown = card(ids::toast(id), toast, close, cx)
        .when(clicked.is_some(), |card| card.cursor_pointer())
        .on_click(move |_, window, cx| {
            if let Some(clicked) = &clicked {
                clicked(window, cx);
            }
            dismiss(id, cx);
        })
        .test_support();
    entering(shown, ids::toast_entered(id), cx)
}

impl RenderOnce for Layer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cards: Vec<AnyElement> = self
            .0
            .into_iter()
            .map(|item| {
                let frame = ids::toast_place(item.place);
                let edge = Reveal::new(&frame, item.stays(), item.since(), window, cx);
                let card = standing(item.id, &item.toast, cx);
                edge.wrap(div().w_full().pb(space::S2).child(card))
            })
            .collect();
        let column = v_flex()
            .id(ids::TOASTS)
            .w(width::TOAST)
            .max_w_full()
            .children(cards)
            .test_support();
        h_flex()
            .absolute()
            .map(|layer| match self.1 {
                Side::Top => layer.top(size::HEAD + space::S2),
                Side::Bottom => layer.bottom(space::S2),
            })
            .left(space::S3)
            .right(space::S3)
            .items_start()
            .justify_center()
            .child(column)
    }
}
