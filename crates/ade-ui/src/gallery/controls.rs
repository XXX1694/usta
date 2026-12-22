use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, BoxShadow, Div, Entity, Hsla, SharedString, ViewElement, Window, div,
};

use super::components::gallery_id;
use crate::fill;
use crate::tokens::{Type, inner_ring, press, radius, size, space, width};
use crate::widgets::Idle as _;
use crate::words::Words as _;

const STATES: [&str; 6] = ["Rest", "Pointer", "Pressed", "Keyboard", "Loading", "Off"];
const WRITTEN: &str = "Keep the header sticky";
const COMPOSER: &str = "gallery-composer";
const HINT: &str = "What to do instead";

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Rest,
    Pointer,
    Pressed,
    Keyboard,
    Loading,
    Off,
}

const ALL: [State; 6] = [
    State::Rest,
    State::Pointer,
    State::Pressed,
    State::Keyboard,
    State::Loading,
    State::Off,
];

fn ringed(cx: &App) -> Vec<BoxShadow> {
    inner_ring(cx.theme().ring)
}

fn posed(button: Button, state: State, pointer: Hsla, pressed: Hsla, cx: &App) -> Button {
    match state {
        State::Pointer => button.bg(pointer),
        State::Pressed => button.bg(pressed).top(press::DEPTH),
        State::Keyboard => button.shadow(ringed(cx)),
        State::Loading => button.loading(true),
        State::Rest | State::Off => button,
    }
}

fn commit(state: State, at: usize, cx: &App) -> Button {
    let theme = cx.theme();
    let button = Button::new(gallery_id("commit", at))
        .label("Allow")
        .commit(state == State::Off, cx);
    let button = posed(button, state, theme.primary_hover, theme.primary_active, cx);
    if state == State::Keyboard {
        return button.shadow(Vec::new());
    }
    button
}

fn solid(state: State, at: usize, cx: &App) -> AnyElement {
    let ring = div()
        .absolute()
        .inset(space::S0_5)
        .rounded(radius::SM)
        .border_1()
        .border_color(cx.theme().primary_foreground);
    div()
        .relative()
        .child(commit(state, at, cx))
        .when(state == State::Keyboard, |button| button.child(ring))
        .into_any_element()
}

fn receding(state: State, at: usize, cx: &App) -> Button {
    let near = matches!(state, State::Pointer | State::Pressed | State::Keyboard);
    let button = Button::new(gallery_id("receding", at))
        .label("Opus")
        .receding(COMPOSER, near, cx)
        .idle(cx, state == State::Off);
    posed(button, state, fill::hover(cx), fill::pressed(cx), cx)
}

fn word(label: &'static str, ink: Hsla, state: State, at: usize, cx: &App) -> Button {
    let button = Button::new(gallery_id(label, at))
        .label(label)
        .word(ink, cx)
        .idle(cx, state == State::Off);
    posed(button, state, fill::hover(cx), fill::pressed(cx), cx)
}

fn glyph(state: State, at: usize, cx: &App) -> Button {
    let button = Button::new(gallery_id("glyph", at))
        .ghost()
        .icon(IconName::Pin)
        .text_color(cx.theme().muted_foreground)
        .idle(cx, state == State::Off);
    posed(button, state, fill::hover(cx), fill::pressed(cx), cx)
}

fn lane(child: impl IntoElement) -> Div {
    h_flex().flex_none().w(width::LANE_STATE).child(child)
}

fn named(name: &'static str, cx: &App) -> Div {
    div()
        .flex_none()
        .w(width::LABEL)
        .text_right()
        .type_note()
        .text_color(cx.theme().muted_foreground)
        .child(name)
}

fn row(name: &'static str, cells: impl Iterator<Item = AnyElement>, cx: &App) -> Div {
    h_flex()
        .gap(space::S5)
        .h(size::ROW_XL)
        .child(named(name, cx))
        .children(cells.map(lane))
}

fn line(name: &'static str, state: &Entity<InputState>, ink: Hsla, off: bool, cx: &App) -> Div {
    v_flex()
        .w(width::NAME)
        .gap(space::S2)
        .child(
            div().w_full().border_b_1().border_color(ink).child(
                div().ml(-size::FIELD_INSET).child(
                    Input::new(state)
                        .appearance(false)
                        .type_body()
                        .disabled(off),
                ),
            ),
        )
        .child(
            div()
                .type_note()
                .text_color(cx.theme().muted_foreground)
                .child(name),
        )
}

struct Sheet;

impl IntoElement for Sheet {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }
}

fn kept(
    key: &'static str,
    text: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    window.use_keyed_state(SharedString::from(key), cx, |window, cx| {
        InputState::new(window, cx)
            .placeholder(HINT)
            .default_value(text)
    })
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let empty = kept("controls-empty", "", window, cx);
        let off = kept("controls-off", "", window, cx);
        let written = kept("controls-written", WRITTEN, window, cx);
        let theme = cx.theme();
        let (ink, amber) = (theme.foreground, fill::waiting(cx));
        let heads = h_flex()
            .gap(space::S5)
            .child(named("", cx))
            .children(STATES.map(|state| {
                lane(
                    div()
                        .type_note()
                        .text_color(cx.theme().muted_foreground)
                        .child(state),
                )
            }));
        let each = || ALL.into_iter().enumerate();
        let fields = h_flex()
            .items_start()
            .gap(space::S5)
            .pt(space::S6)
            .child(named("A field", cx))
            .child(line("Rest", &empty, theme.input, false, cx))
            .child(line("Typing", &written, theme.ring, false, cx))
            .child(line("Written", &written, theme.input, false, cx))
            .child(line("Off", &off, theme.border, true, cx));
        v_flex()
            .gap(space::S2)
            .child(heads)
            .child(row(
                "The one action",
                each().map(|(at, state)| solid(state, at, cx)),
                cx,
            ))
            .child(row(
                "A word",
                each()
                    .map(|(at, state)| word("Allow always", ink, state, at, cx).into_any_element()),
                cx,
            ))
            .child(row(
                "What waits",
                each().map(|(at, state)| word("Answer", amber, state, at, cx).into_any_element()),
                cx,
            ))
            .child(row(
                "In the composer",
                each().map(|(at, state)| receding(state, at, cx).into_any_element()),
                cx,
            ))
            .child(row(
                "A tool",
                each().map(|(at, state)| glyph(state, at, cx).into_any_element()),
                cx,
            ))
            .child(fields)
    }
}

pub fn controls(_: &App) -> AnyElement {
    Sheet.into_any_element()
}
