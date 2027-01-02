use std::path::Path;

use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, Pixels, SharedString, Window, div};

use super::album::Face;
use super::flight::{in_flight, words_after};
use super::tile::{
    developed, longest_note, name_of, note_of, room_for, short, signed, still, whole_room_for,
};
use super::{Piece, Stands};
use crate::carried::{Failed, Kind};
use crate::glass::{is_a_look, name_of_an_element};
use crate::pulse::in_time;
use crate::tokens::{motion as timing, share, shelf as shape};
use crate::widgets::row_icon;

pub(super) struct Shown {
    pub square: AnyElement,
    pub words: Option<(String, String)>,
    pub room: Option<Pixels>,
    pub words_come: f32,
    pub spoken: String,
    pub hint: Option<SharedString>,
}

impl Shown {
    fn new(square: impl IntoElement, spoken: impl Into<String>) -> Self {
        Self {
            square: square.into_any_element(),
            words: None,
            room: None,
            words_come: 1.,
            spoken: spoken.into(),
            hint: None,
        }
    }

    fn saying(mut self, words: (String, String), window: &Window) -> Self {
        self.room = Some(whole_room_for(&words, window));
        self.words = Some(words);
        self
    }

    fn named(mut self, path: &Path, note: String, window: &Window) -> Self {
        let name = short(&name_of(path));
        self.room = Some(room_for(&(name.clone(), longest_note(path)), window));
        self.words = Some((name, note));
        self.hint = Some(say::common::show_in_finder().into());
        self
    }
}

fn breathing(ink: Hsla) -> AnyElement {
    in_time(timing::MARK, move |at| {
        let share = 1.0 - (at * std::f32::consts::TAU).cos();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_color(ink)
            .opacity(1.0 - share / 2.0 * share::BREATHES)
            .child(row_icon(IconName::Image))
            .into_any_element()
    })
    .into_any_element()
}

fn coming(is_promised: bool, is_late: bool, window: &Window, cx: &App) -> Shown {
    let shown = Shown::new(
        breathing(cx.theme().muted_foreground),
        say::session::coming(),
    );
    let words = match (is_promised, is_late) {
        (true, _) => (
            say::session::coming(),
            say::session::sends_when_it_arrives(),
        ),
        (false, true) => (
            say::session::still_coming(),
            say::session::other_app_is_slow(),
        ),
        (false, false) if cx.reduce_motion() => {
            (say::session::coming(), say::session::from_another_app())
        }
        (false, false) => return shown,
    };
    shown.saying((words.0.to_owned(), words.1.to_owned()), window)
}

fn lost(why: Failed, holds_the_message: bool, window: &Window, cx: &App) -> Shown {
    let (title, way_on) = match why {
        Failed::NotCome => (
            say::session::didnt_arrive(),
            say::session::save_it_then_drop(),
        ),
        Failed::Silent => (
            say::window::other_app_didnt_answer(),
            say::session::save_it_then_drop(),
        ),
        Failed::Forbidden => (
            say::session::macos_didnt_let_usta(),
            say::session::allow_it_in_system(),
        ),
        Failed::NotReadable => (
            say::session::claude_cant_read_it(),
            say::session::save_it_as_png(),
        ),
    };
    let note = match holds_the_message {
        true => format!("{} {way_on}", say::session::not_sent()),
        false => way_on.to_owned(),
    };
    let sign = signed(IconName::ImageOff, cx).text_color(cx.theme().danger);
    Shown::new(sign, format!("{title}. {note}")).saying((title.to_owned(), note), window)
}

fn as_a_path(path: &Path, known: Option<&Face>, window: &Window, cx: &App) -> Shown {
    let name = name_of(path);
    let seen = match known {
        Some(Face::Here(seen, since)) => seen.still.as_ref().map(|image| (image, since)),
        _ => None,
    };
    let square = match seen {
        Some((image, since)) => still(image, developed(*since, window, cx), cx),
        None => signed(Kind::Picture.icon(), cx).into_any_element(),
    };
    let note = say::guests::as_a_path().to_owned();
    Shown::new(square, format!("{name}, {note}")).named(path, note, window)
}

fn here(path: &Path, known: Option<&Face>, window: &Window, cx: &App) -> Shown {
    let (name, kind) = (name_of(path), Kind::of(path));
    match known {
        Some(Face::Here(seen, since)) => {
            let note = note_of(path, seen);
            let spoken = format!("{name}, {note}");
            let square = match &seen.still {
                Some(image) => in_flight(path, image, window, cx)
                    .unwrap_or_else(|| still(image, developed(*since, window, cx), cx)),
                None => signed(seen.kind.icon(), cx).into_any_element(),
            };
            if let Some(element) = &seen.element {
                let words = name_of_an_element(element);
                let spoken = format!("{}, {}", words.0, words.1);
                let is_whole = is_a_look(element);
                let words = match is_whole {
                    true => words,
                    false => (short(&words.0), words.1),
                };
                let mut shown = Shown::new(square, spoken.clone()).saying(words, window);
                if is_whole {
                    shown.room = shown.room.map(|room| room.min(shape::LANDING.px()));
                }
                shown.hint = Some(spoken.into());
                shown.words_come = words_after(path, window, cx);
                return shown;
            }
            let mut shown = Shown::new(square, spoken.clone());
            if seen.kind == Kind::Picture && seen.still.is_some() {
                shown.hint = Some(spoken.into());
                return shown;
            }
            shown.named(path, note, window)
        }
        Some(Face::Gone) => Shown::new(
            signed(kind.icon(), cx),
            format!("{name}, {}", say::session::not_there_any_more()),
        )
        .saying(
            (short(&name), say::session::not_there_any_more().to_owned()),
            window,
        ),
        _ if kind == Kind::Picture => Shown::new(signed(kind.icon(), cx), name),
        _ => Shown::new(signed(kind.icon(), cx), name).named(path, kind.word().to_owned(), window),
    }
}

pub(super) fn shown(
    piece: &Piece,
    known: Option<&Face>,
    (is_promised, sees_pictures): (bool, bool),
    window: &Window,
    cx: &App,
) -> Shown {
    match &piece.stands {
        Stands::Coming { is_late } => coming(is_promised, *is_late, window, cx),
        Stands::Lost {
            why,
            holds_the_message,
        } => lost(*why, *holds_the_message, window, cx),
        Stands::Here(path)
            if !sees_pictures
                && Kind::of(path) == Kind::Picture
                && !matches!(known, Some(Face::Gone)) =>
        {
            as_a_path(path, known, window, cx)
        }
        Stands::Here(path) => here(path, known, window, cx),
    }
}
