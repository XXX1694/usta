use ade_core::SessionId;
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, Size, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, Role, SharedString, TestSupportExt, Window, div};

use super::album::Face;
use super::tile::{developed, name_of, note_of, room_for, short, signed, square, still, told};
use super::{Landing, Piece, SessionView, Stands};
use crate::carried::Kind;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::{Edge, Reveal};
use crate::pulse::in_time;
use crate::tokens::{Type, motion as timing, radius, shelf as shape, space};
use crate::widgets::row_icon;

const PIECE: &str = "piece";
const REMOVE: &str = "Remove";
const COMING: &str = "Coming";
const GOES_THEN: &str = "Then your message goes";
const LATE: &str = "Still coming";
const LATE_NOTE: &str = "Its app prepares it";
const LOST: &str = "It did not come";
const LOST_NOTE: &str = "Save it, then drag the file";
const GONE: &str = "Not there any more";
const BREATHES: f32 = 0.45;

struct Shown {
    square: AnyElement,
    words: Option<(String, String)>,
    spoken: String,
}

fn shown(
    piece: &Piece,
    known: Option<&Face>,
    is_promised: bool,
    window: &Window,
    cx: &App,
) -> Shown {
    let theme = cx.theme();
    match &piece.stands {
        Stands::Coming { is_late } => {
            let ink = theme.muted_foreground;
            let breathing = in_time(timing::MARK, move |at| {
                let share = 1.0 - (at * std::f32::consts::TAU).cos();
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(ink)
                    .opacity(1.0 - share / 2.0 * BREATHES)
                    .child(row_icon(IconName::Image))
                    .into_any_element()
            });
            Shown {
                square: breathing.into_any_element(),
                words: match (is_promised, is_late) {
                    (true, _) => Some((COMING.to_owned(), GOES_THEN.to_owned())),
                    (false, true) => Some((LATE.to_owned(), LATE_NOTE.to_owned())),
                    (false, false) => None,
                },
                spoken: COMING.to_owned(),
            }
        }
        Stands::Lost => Shown {
            square: signed(IconName::ImageOff, cx)
                .text_color(theme.danger)
                .into_any_element(),
            words: Some((LOST.to_owned(), LOST_NOTE.to_owned())),
            spoken: format!("{LOST}. {LOST_NOTE}"),
        },
        Stands::Here(path) => {
            let name = name_of(path);
            let kind = Kind::of(path);
            match known {
                Some(Face::Here(seen, since)) => {
                    let note = note_of(path, seen);
                    let square = match &seen.still {
                        Some(image) => still(image, developed(*since, window, cx), cx),
                        None => signed(seen.kind.icon(), cx).into_any_element(),
                    };
                    let is_seen = seen.kind == Kind::Picture && seen.still.is_some();
                    Shown {
                        square,
                        spoken: format!("{name}, {note}"),
                        words: (!is_seen).then(|| (short(&name), note)),
                    }
                }
                Some(Face::Gone) => Shown {
                    square: signed(kind.icon(), cx).into_any_element(),
                    spoken: format!("{name}, {GONE}"),
                    words: Some((short(&name), GONE.to_owned())),
                },
                _ => Shown {
                    square: signed(kind.icon(), cx).into_any_element(),
                    spoken: name.clone(),
                    words: (kind != Kind::Picture).then(|| (short(&name), kind.word().to_owned())),
                },
            }
        }
    }
}

fn uncovered(edge: Edge, natural: Pixels, body: impl IntoElement) -> AnyElement {
    let body = h_flex()
        .w(natural)
        .h(shape::TILE)
        .flex_none()
        .items_center()
        .opacity(edge.words)
        .child(body);
    if edge == Edge::WHOLE {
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

fn close(session: SessionId, id: u64, cx: &Context<SessionView>) -> impl IntoElement {
    let theme = cx.theme();
    let hover = fill::pressed(cx);
    div().absolute().top(space::S0_5).right(space::S0_5).child(
        div()
            .id(ids::piece_remove(id))
            .size(shape::CLOSE)
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme.popover)
            .border_1()
            .border_color(theme.border)
            .text_color(theme.foreground)
            .invisible()
            .group_hover(PIECE, |sign| sign.visible())
            .hover(move |sign| sign.bg(hover))
            .role(Role::Button)
            .aria_label(REMOVE)
            .kept_by_keyboard()
            .on_click(cx.listener(move |view, _, window, cx| {
                cx.stop_propagation();
                view.remove_piece(session, id, window, cx);
            }))
            .child(Icon::new(IconName::X).with_size(Size::Size(shape::CLOSE_SIGN)))
            .test_support(),
    )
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
        spoken,
    } = shown(piece, known, view.shelf.is_promised(session), window, cx);
    let since = piece.gone.or(piece.since);
    let edge = match stands {
        true => Edge::WHOLE,
        false => Edge::shown(piece.is_there(), since, window, cx),
    };
    let room = words.as_ref().map(|words| room_for(words, window));
    let hint = SharedString::from(spoken.clone());
    let has_words = words.is_some();
    let body = h_flex()
        .id(ids::piece(id))
        .group(PIECE)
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
        .when(!has_words, |body| {
            body.tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
        })
        .child(
            square(shape::TILE, cx)
                .child(inside)
                .child(close(session, id, cx)),
        )
        .children(words.zip(room).map(|(words, room)| told(words, room, cx)))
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
    uncovered(edge, shape::TILE + room.unwrap_or(space::S2), body)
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
    uncovered(edge, shape::TILE + shape::NAME * 1.5, body)
}

pub(in crate::session) fn shelf(
    view: &mut SessionView,
    session: SessionId,
    window: &Window,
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
    let rows = div()
        .id(ids::SHELF)
        .w_full()
        .pb(space::S2)
        .child(rows)
        .test_support();
    Some(reveal.wrap(rows))
}
