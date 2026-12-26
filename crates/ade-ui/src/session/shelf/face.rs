use std::cell::Cell;
use std::rc::Rc;

use ade_core::{Ability, AgentKind, SessionId};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::transition;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, Size, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, Pixels, Role, SharedString, TestSupportExt, Window, canvas,
    div,
};

use super::telling::{Shown, shown};
use super::tile::{square, told};
use super::{Landing, Piece, SessionView};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::{self, Edge, Reveal};
use crate::tokens::{Type, radius, shelf as shape, space};
use crate::widgets::row_icon;

const TAKES_IT_OUT: &str = "shelf-takes-it-out";

fn uncovered(edge: Edge, is_there: bool, natural: Pixels, body: impl IntoElement) -> AnyElement {
    let body = h_flex()
        .w(natural)
        .h(shape::TILE)
        .flex_none()
        .items_center()
        .opacity(edge.words)
        .child(body);
    if is_there {
        return body.into_any_element();
    }
    div()
        .w(natural * edge.opened)
        .h(shape::TILE)
        .flex_none()
        .overflow_hidden()
        .child(body)
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Out {
    OverThePicture,
    BesideTheWords,
}

fn close(session: SessionId, id: u64, stands: Out, cx: &Context<SessionView>) -> impl IntoElement {
    let theme = cx.theme();
    let (hover, bright) = (fill::pressed(cx), theme.foreground);
    let cross = div()
        .size(shape::CLOSE)
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(IconName::X).with_size(Size::Size(shape::CLOSE_SIGN)));
    let cross = match stands {
        Out::OverThePicture => cross
            .rounded_full()
            .bg(theme.popover)
            .border_1()
            .border_color(theme.border)
            .text_color(theme.foreground)
            .group_hover(TAKES_IT_OUT, move |cross| cross.bg(hover)),
        Out::BesideTheWords => cross
            .text_color(fill::idle(cx))
            .group_hover(TAKES_IT_OUT, move |cross| cross.text_color(bright)),
    };
    div()
        .id(ids::piece_remove(id))
        .group(TAKES_IT_OUT)
        .flex_none()
        .size(shape::CLOSE_REACH)
        .flex()
        .items_center()
        .justify_center()
        .map(|reach| match stands {
            Out::OverThePicture => reach.absolute().top_0().right_0(),
            Out::BesideTheWords => reach.mt(space::S2),
        })
        .role(Role::Button)
        .aria_label(say::session::remove())
        .kept_by_keyboard()
        .on_click(cx.listener(move |view, _, window, cx| {
            cx.stop_propagation();
            view.remove_piece(session, id, window, cx);
        }))
        .child(cross)
        .test_support()
}

fn sees_pictures(view: &SessionView, session: SessionId, cx: &App) -> bool {
    let known = view.cockpit.read(cx).state().session(session);
    known.is_none_or(|known| known.agent != AgentKind::Acp || known.can(Ability::TakesPictures))
}

fn piece(
    view: &SessionView,
    session: SessionId,
    piece: &Piece,
    stands: bool,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let id = piece.id;
    let known = piece.shows().and_then(|path| view.shelf.album.face(path));
    let Shown {
        square: inside,
        words,
        room,
        words_come,
        spoken,
        hint,
    } = shown(
        piece,
        known,
        (
            view.shelf.is_promised(session),
            sees_pictures(view, session, cx),
        ),
        window,
        cx,
    );
    let is_there = piece.is_there();
    let has_words = words.is_some();
    let edge = match stands {
        true => Edge::WHOLE,
        false => Edge::shown(is_there, piece.gone.or(piece.since), window, cx),
    };
    let body = h_flex()
        .id(ids::piece(id))
        .role(Role::Button)
        .aria_label(spoken)
        .rounded(radius::LG)
        .relative()
        .cursor_pointer()
        .kept_by_keyboard()
        .on_click(cx.listener(move |view, _, window, cx| {
            view.open_piece(session, id, window, cx);
        }))
        .on_key_down(cx.listener(move |view, event, window, cx| {
            view.piece_key(id, event, window, cx);
        }))
        .when_some(hint, |body, hint| {
            body.tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
        })
        .child(
            square(shape::TILE, cx)
                .child(inside)
                .children((!has_words).then(|| close(session, id, Out::OverThePicture, cx))),
        )
        .children(
            words
                .zip(room)
                .map(|(words, room)| motion::risen(told(words, room, cx), words_come)),
        )
        .children(has_words.then(|| {
            let cross = close(session, id, Out::BesideTheWords, cx);
            div()
                .self_start()
                .ml(-space::S2)
                .opacity(words_come)
                .child(cross)
        }))
        .when(piece.focus.is_focused(window), |body| {
            body.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius::LG)
                    .border_2()
                    .border_color(cx.theme().ring),
            )
        })
        .test_support()
        .track_focus(&piece.focus);
    let beside = room.map(|room| room + shape::CLOSE_REACH - space::S2);
    let natural = shape::TILE + beside.unwrap_or(space::S2);
    uncovered(edge, is_there || stands, natural, body)
}

fn landing(landing: &Landing, stands_alone: bool, window: &Window, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let place = div()
        .flex_none()
        .size(shape::TILE)
        .rounded(radius::LG)
        .border_1()
        .border_dashed()
        .border_color(theme.ring)
        .flex()
        .items_center()
        .justify_center()
        .text_color(theme.ring)
        .child(row_icon(IconName::ArrowDownToLine));
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .pl(space::S3)
        .justify_center()
        .child(
            div()
                .truncate()
                .type_body()
                .text_color(theme.foreground)
                .child(landing.title),
        )
        .child(
            div()
                .truncate()
                .type_note()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(landing.note.clone())),
        );
    let body = h_flex()
        .id(ids::SHELF_LANDING)
        .w_full()
        .child(place)
        .child(words)
        .test_support();
    let edge = match stands_alone {
        true => Edge::WHOLE,
        false => Edge::shown(landing.is_over, landing.since, window, cx),
    };
    uncovered(edge, true, shape::TILE + shape::LANDING, body)
}

pub(in crate::session) fn shelf(
    view: &mut SessionView,
    session: SessionId,
    window: &mut Window,
    cx: &mut Context<SessionView>,
) -> Option<AnyElement> {
    view.turn_the_shelf(session, cx);
    for path in view.shelf.files(session) {
        view.look_at(&path, cx);
    }
    let state = &view.shelf;
    let reveal = Reveal::new(&ids::SHELF.into(), state.is_open, state.since, window, cx);
    let pieces = state.pieces(session);
    if !reveal.shown() || (pieces.is_empty() && state.landing.is_none()) {
        state.tall.set(None);
        return None;
    }
    let landed = state
        .landing
        .as_ref()
        .map(|known| landing(known, pieces.is_empty(), window, cx));
    let row = h_flex()
        .w_full()
        .flex_wrap()
        .gap_y(space::S2)
        .children(
            pieces
                .iter()
                .map(|known| piece(view, session, known, !state.is_open, window, cx)),
        )
        .children(landed);
    let rows = div()
        .w_full()
        .max_h(shape::TILE * shape::ROWS)
        .overflow_y_scrollbar()
        .child(row);
    let tall = state.tall.clone();
    let rows = div()
        .relative()
        .w_full()
        .pb(space::S3)
        .child(rows)
        .child(measured(tall.clone(), cx.entity()));
    let height = tall.get().map(|natural| {
        let id = ids::shelf_height(session);
        transition(id, natural, motion::glides(), window, cx)
    });
    let rows = div()
        .id(ids::SHELF)
        .w_full()
        .overflow_hidden()
        .when_some(height, |rows, height| rows.h(height))
        .child(rows)
        .test_support();
    let shelf = div().w_full().mb(-space::S1).child(reveal.wrap(rows));
    Some(shelf.into_any_element())
}

fn measured(tall: Rc<Cell<Option<Pixels>>>, view: Entity<SessionView>) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let natural = Some(bounds.size.height);
            if tall.replace(natural) != natural {
                window.defer(cx, move |_, cx| view.update(cx, |_, cx| cx.notify()));
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}
