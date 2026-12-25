use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Hsla, Role, SharedString, TestSupportExt, Window, div,
};

use super::Triage;
use crate::fill;
use crate::ids;
use crate::key_caps::first_keys;
use crate::motion::Reveal;
use crate::session::sheet::Sheet;
use crate::shortcuts::NextNeedsYou;
use crate::tokens::{Type, home, press, size, space};
use crate::words::Words as _;

const MOST_SEGMENTS: usize = 10;

fn segment(ink: Hsla) -> Div {
    div()
        .flex_none()
        .w(home::SEGMENT)
        .h(size::STRIPE)
        .rounded_full()
        .bg(ink)
}

fn segments((at, all): (usize, usize), cx: &App) -> Option<Div> {
    let ink = |place: usize| match place.cmp(&at) {
        std::cmp::Ordering::Less => fill::idle(cx),
        std::cmp::Ordering::Equal => cx.theme().foreground,
        std::cmp::Ordering::Greater => cx.theme().border,
    };
    (all <= MOST_SEGMENTS).then(|| {
        h_flex()
            .flex_none()
            .gap(space::S1)
            .children((1..=all).map(|place| segment(ink(place))))
    })
}

fn body(triage: &Entity<Triage>, place: (usize, usize), window: &Window, cx: &App) -> AnyElement {
    let said = SharedString::from(say::triage::place(place.0, place.1));
    let quiet = cx.theme().muted_foreground;
    let keys = first_keys(&NextNeedsYou, window)
        .map(|keys| div().type_caption().text_color(fill::idle(cx)).child(keys));
    let (put_off, left) = (triage.clone(), triage.clone());
    let later = Button::new(ids::TRIAGE_LATER)
        .label(say::triage::later())
        .word(cx.theme().foreground, cx)
        .children(keys)
        .tooltip(say::triage::later_hint())
        .on_click(move |_, window, cx| {
            put_off.update(cx, |triage, cx| triage.puts_off(window, cx));
        });
    let leave = Button::new(ids::TRIAGE_LEAVE)
        .ghost()
        .text_color(quiet)
        .icon(IconName::X)
        .tooltip(say::triage::leave())
        .on_click(move |_, _, cx| left.update(cx, |triage, cx| triage.leaves(cx)));
    h_flex()
        .id(ids::TRIAGE)
        .role(Role::Group)
        .aria_label(said.clone())
        .w_full()
        .h(size::ROW_LG)
        .gap(space::S3)
        .child(div().flex_none().type_meta().tabular().child(said))
        .children(segments(place, cx))
        .child(div().flex_1())
        .child(
            h_flex()
                .flex_none()
                .mr(-press::PAD)
                .child(later)
                .child(leave),
        )
        .test_support()
        .into_any_element()
}

pub(crate) fn strip(
    triage: &Entity<Triage>,
    sheet: Sheet,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    let state = triage.read(cx);
    let place = state.place();
    let reveal = Reveal::new(
        &ids::TRIAGE.into(),
        place.is_some(),
        state.turned,
        window,
        cx,
    );
    if !reveal.shown() {
        return None;
    }
    let body = body(triage, place.unwrap_or(state.told), window, cx);
    let row = sheet.row(None, body).flex_none();
    Some(reveal.clip(row, size::ROW_LG.px()))
}
