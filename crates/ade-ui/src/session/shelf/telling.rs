use std::path::Path;

use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, Pixels, SharedString, Window, div};

use super::album::Face;
use super::tile::{
    developed, longest_note, name_of, note_of, room_for, short, signed, still, whole_room_for,
};
use super::{Piece, Stands};
use crate::carried::{Failed, Kind, SILENT};
use crate::pulse::in_time;
use crate::tokens::motion as timing;
use crate::widgets::row_icon;

const COMING: &str = "Coming";
const FROM_AN_APP: &str = "From another app";
const GOES_THEN: &str = "Sends when it arrives";
const LATE: &str = "Still coming";
const LATE_NOTE: &str = "The other app is slow";
const LOST: &str = "Didn't arrive";
const SAVE_IT: &str = "Save it, then drop the file";
const FORBIDDEN: &str = "macOS didn't let Usta read it";
const ALLOW_IT: &str = "Allow it in System Settings";
const UNREADABLE: &str = "Claude can't read it";
const CHANGE_IT: &str = "Save it as PNG or JPEG";
const NOT_SENT: &str = "Not sent.";
const REVEAL: &str = "Show in Finder";
const GONE: &str = "Not there any more";
const BREATHES: f32 = 0.45;

pub(super) struct Shown {
    pub square: AnyElement,
    pub words: Option<(String, String)>,
    pub room: Option<Pixels>,
    pub spoken: String,
    pub hint: Option<SharedString>,
}

impl Shown {
    fn new(square: impl IntoElement, spoken: impl Into<String>) -> Self {
        Self {
            square: square.into_any_element(),
            words: None,
            room: None,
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
        self.hint = Some(REVEAL.into());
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
            .opacity(1.0 - share / 2.0 * BREATHES)
            .child(row_icon(IconName::Image))
            .into_any_element()
    })
    .into_any_element()
}

fn coming(is_promised: bool, is_late: bool, window: &Window, cx: &App) -> Shown {
    let shown = Shown::new(breathing(cx.theme().muted_foreground), COMING);
    let words = match (is_promised, is_late) {
        (true, _) => (COMING, GOES_THEN),
        (false, true) => (LATE, LATE_NOTE),
        (false, false) if cx.reduce_motion() => (COMING, FROM_AN_APP),
        (false, false) => return shown,
    };
    shown.saying((words.0.to_owned(), words.1.to_owned()), window)
}

fn lost(why: Failed, holds_the_message: bool, window: &Window, cx: &App) -> Shown {
    let (title, way_on) = match why {
        Failed::NotCome => (LOST, SAVE_IT),
        Failed::Silent => (SILENT, SAVE_IT),
        Failed::Forbidden => (FORBIDDEN, ALLOW_IT),
        Failed::NotReadable => (UNREADABLE, CHANGE_IT),
    };
    let note = match holds_the_message {
        true => format!("{NOT_SENT} {way_on}"),
        false => way_on.to_owned(),
    };
    let sign = signed(IconName::ImageOff, cx).text_color(cx.theme().danger);
    Shown::new(sign, format!("{title}. {note}")).saying((title.to_owned(), note), window)
}

fn here(path: &Path, known: Option<&Face>, window: &Window, cx: &App) -> Shown {
    let (name, kind) = (name_of(path), Kind::of(path));
    match known {
        Some(Face::Here(seen, since)) => {
            let note = note_of(path, seen);
            let spoken = format!("{name}, {note}");
            let square = match &seen.still {
                Some(image) => still(image, developed(*since, window, cx), cx),
                None => signed(seen.kind.icon(), cx).into_any_element(),
            };
            let mut shown = Shown::new(square, spoken.clone());
            if seen.kind == Kind::Picture && seen.still.is_some() {
                shown.hint = Some(spoken.into());
                return shown;
            }
            shown.named(path, note, window)
        }
        Some(Face::Gone) => Shown::new(signed(kind.icon(), cx), format!("{name}, {GONE}"))
            .saying((short(&name), GONE.to_owned()), window),
        _ if kind == Kind::Picture => Shown::new(signed(kind.icon(), cx), name),
        _ => Shown::new(signed(kind.icon(), cx), name).named(path, kind.word().to_owned(), window),
    }
}

pub(super) fn shown(
    piece: &Piece,
    known: Option<&Face>,
    is_promised: bool,
    window: &Window,
    cx: &App,
) -> Shown {
    match &piece.stands {
        Stands::Coming { is_late } => coming(is_promised, *is_late, window, cx),
        Stands::Lost {
            why,
            holds_the_message,
        } => lost(*why, *holds_the_message, window, cx),
        Stands::Here(path) => here(path, known, window, cx),
    }
}
