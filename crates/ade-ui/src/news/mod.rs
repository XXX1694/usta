mod clip;
mod film;
mod rest;
mod told;

use ade_release::Release;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogEntrance;
use gpui_kit::component::{ActiveTheme, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, SharedString, TestSupportExt, Window, div};

use self::clip::Clip;
use self::film::{film, still};
use self::rest::Rest;
use self::told::{MOST, NEWEST_FIRST, Piece, between};
use crate::feather::{Mood, feather};
use crate::release::count;
use crate::text_size::within;
use crate::tokens::motion::UNFOLDED;
use crate::tokens::scale::Size;
use crate::tokens::{Type, news, radius, space};
use crate::words::Words as _;
use crate::{ids, layout_memory, release};

const BEFORE: &str = "v0.5.2";
const LOOKS: usize = 20;

pub(crate) fn titles_of(here: &Release) -> Vec<&'static str> {
    told::titles_of(here)
}

pub(crate) fn soon(window: &mut Window, cx: &mut App) {
    let was_here = layout_memory::current(cx).release_asked_at.is_some();
    window
        .spawn(cx, async move |cx| {
            for _ in 0..LOOKS {
                cx.background_executor().timer(UNFOLDED).await;
                let here = cx.update(|_, cx| release::here(cx));
                let Ok(here) = here else { return };
                if let Some(here) = here {
                    cx.update(|window, cx| show_once(&here, was_here, window, cx))
                        .ok();
                    return;
                }
            }
        })
        .detach();
}

pub fn show_once(here: &Release, was_here: bool, window: &mut Window, cx: &mut App) {
    let kept = layout_memory::current(cx);
    let tag = here.tag();
    if kept.release_seen.as_deref() == Some(&tag) || window.has_active_dialog(cx) {
        return;
    }
    let seen = kept.release_seen.as_deref().and_then(Release::tagged);
    let before = seen.or_else(|| was_here.then(|| Release::tagged(BEFORE)).flatten());
    layout_memory::change(cx, |kept| kept.release_seen = Some(tag));
    let pieces = before.map_or_else(Vec::new, |before| between(&before, here));
    if !pieces.is_empty() {
        open(here.clone(), pieces, window, cx);
    }
}

pub(crate) fn stills(moments: &[u32], cx: &App) -> Vec<Vec<AnyElement>> {
    let Some(release) = Release::tagged(BEFORE) else {
        return Vec::new();
    };
    let films = NEWEST_FIRST.iter().filter_map(|piece| piece.clip.as_ref());
    let stills = |clip: &'static Clip| {
        let moments = moments.iter();
        moments
            .map(|ms| still(clip, *ms, release.clone(), cx))
            .collect()
    };
    films.map(stills).collect()
}

fn wide(count: usize) -> Pixels {
    match count {
        1 => news::ALONE,
        2 => news::HALF,
        _ => news::CELL,
    }
}

fn window_of(count: usize) -> Size {
    match count {
        1 => news::WINDOW_ALONE,
        _ => news::WINDOW,
    }
}

fn open(here: Release, mut pieces: Vec<&'static Piece>, window: &mut Window, cx: &mut App) {
    let others = pieces.split_off(pieces.len().min(MOST));
    let rest = (!others.is_empty()).then(|| cx.new(|_| Rest::of(others)));
    let first = cx.focus_handle();
    let focus = first.clone();
    let tells = count::is_to_tell(cx);
    count::has_told(cx);
    window.open_dialog(cx, move |dialog, window, cx| {
        let columns = pieces.iter();
        let columns = columns.map(|piece| column(piece, wide(pieces.len()), &here, window, cx));
        let columns = h_flex()
            .w_full()
            .items_start()
            .justify_between()
            .gap(news::GAP)
            .children(columns.collect::<Vec<_>>());
        let done = Button::new(ids::NEWS_DONE)
            .label(say::news::done())
            .commit(false, cx)
            .track_focus(&focus)
            .on_click(|_, window, cx| window.close_dialog(cx));
        let told = tells.then(|| div().flex_1().min_w_0().child(count::told(cx)));
        let foot = h_flex().w_full().gap(space::S4).child(done).children(told);
        dialog
            .entrance(DialogEntrance::Fade)
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .px(space::S6)
            .py(space::S5)
            .w(within(window_of(pieces.len()), window))
            .close_button(false)
            .child(
                v_flex()
                    .id(ids::NEWS)
                    .w_full()
                    .gap(space::S6)
                    .child(head(&here, cx))
                    .child(columns)
                    .children(rest.clone())
                    .child(foot)
                    .test_support(),
            )
    });
    first.focus(window, cx);
}

fn head(here: &Release, cx: &App) -> Div {
    let title = SharedString::from(say::update::usta(here.short()));
    h_flex()
        .gap(space::S3)
        .child(feather(here, news::FEATHER.px(), Mood::Whole, cx))
        .child(
            v_flex()
                .child(div().type_title().child(title))
                .child(quiet(say::news::what_is_new(), cx)),
        )
}

fn quiet(line: &'static str, cx: &App) -> Div {
    div()
        .type_caption()
        .text_color(cx.theme().muted_foreground)
        .child(line)
}

fn column(
    piece: &'static Piece,
    wide: Pixels,
    here: &Release,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let title = (piece.title)();
    let shown = piece.clip.as_ref().map(|clip| {
        let id = ids::news_film(piece.name);
        film(id, clip, title, here, wide, window, cx)
    });
    v_flex()
        .w(wide)
        .gap(space::S1)
        .children(shown)
        .child(div().pt(space::S2).type_body().font_medium().child(title))
        .child(quiet((piece.line)(), cx))
}
