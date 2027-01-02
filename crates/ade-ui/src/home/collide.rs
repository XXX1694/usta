use std::rc::Rc;

use ade_git::Met;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Pixels, SharedString, TestSupportExt, Window, div, relative,
};

use super::keys::{Keys, Spot};
use super::leaf::{Columns, Leaf};
use super::line::{on_a_sheet, part_frame, sign};
use crate::cockpit::{Both, Cockpit, Collides, Collision};
use crate::format::split_path;
use crate::names::{Script, short_title};
use crate::surface::Joint;
use crate::tokens::{Type, face, home, press, sheet, size, space, width};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{fill, ids};

const FILES_AT_ONCE: usize = 6;
const SHORTEST_NAME: usize = 10;
const LONGEST_NAME: usize = 28;
const LONGEST_FILE: usize = 26;
const MOST_LINES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Part {
    Line,
    File(usize),
    MoreFiles,
    Acts,
}

#[derive(Clone)]
struct Told {
    words: SharedString,
    lines: usize,
}

#[derive(Clone)]
enum What {
    Line(Told, bool),
    File(usize, Met),
    MoreFiles(usize),
    Acts,
}

#[derive(Clone)]
pub(super) struct Piece {
    collision: Rc<Collision>,
    what: What,
}

#[derive(Default)]
struct Opened(Option<Both>);

fn opened(window: &mut Window, cx: &mut App) -> Entity<Opened> {
    window.use_keyed_state(ids::HOME_COLLISION, cx, |_, _| Opened::default())
}

fn file_name(path: &str) -> String {
    let (_, name) = split_path(path);
    match name.chars().count() > LONGEST_FILE {
        true => name.chars().take(LONGEST_FILE - 1).chain(['…']).collect(),
        false => name.to_owned(),
    }
}

fn sentence(
    collision: &Collision,
    cockpit: &Cockpit,
    columns: Columns,
    window: &Window,
    cx: &App,
) -> Option<Told> {
    let whole = said(collision, cockpit, columns.leaf, LONGEST_NAME)?;
    let room = columns.text - space::S1 - size::ICON_SM.px();
    if Script::words(face::BODY.px()).reaches(&whole, window, cx) <= room {
        return Some(Told {
            words: whole.into(),
            lines: 1,
        });
    }
    let in_a_line = (room / width::LETTER.px()) as usize;
    let bare = said(collision, cockpit, columns.leaf, 0)?;
    let cut_for = |lines: usize| {
        let named = (in_a_line * lines).saturating_sub(bare.chars().count()) / 2;
        let named = named.clamp(SHORTEST_NAME, LONGEST_NAME);
        said(collision, cockpit, columns.leaf, named)
    };
    let lines = match cut_for(2)? == whole {
        true => 2,
        false => MOST_LINES,
    };
    let words = cut_for(lines)?;
    let taken = Script::words(face::BODY.px()).lines(&words, room, window, cx);
    Some(Told {
        words: words.into(),
        lines: taken.min(lines),
    })
}

fn said(collision: &Collision, cockpit: &Cockpit, leaf: Leaf, room: usize) -> Option<String> {
    let clashes: Vec<&Met> = collision.clashes().collect();
    let file = clashes.first().copied().or(collision.files.first());
    let file = file.map(|met| file_name(&met.path));
    let [one, other] = collision.both.map(|id| {
        let session = cockpit.state().session(id)?;
        let is_given = session.given_title.is_some();
        let fits = |name: &str| name.chars().count() <= room;
        Some(match room {
            0 => String::new(),
            _ => short_title(session.shown_title(), is_given, fits),
        })
    });
    let (one, other) = (one?, other?);
    Some(match (collision.ground, file) {
        (Collides::OneFolder, None) => say::collide::in_one_folder(&one, &other),
        (Collides::OneFolder, Some(file)) => {
            say::collide::one_file_of_one_folder(&one, &other, &file)
        }
        (Collides::TwoCopies, Some(file)) if clashes.len() == 1 => match leaf {
            Leaf::Annotated => {
                say::collide::in_one_file(&one, &other, &file, clashes[0].places as usize)
            }
            Leaf::Plain => say::collide::in_this_file(&one, &other, &file),
        },
        (Collides::TwoCopies, _) => say::collide::in_files(&one, &other, clashes.len()),
    })
}

pub(super) fn pieces(
    cockpit: &Entity<Cockpit>,
    columns: Columns,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Vec<Piece>> {
    let open = opened(window, cx).read(cx).0;
    let collisions = cockpit.read(cx).collisions();
    let told = collisions.into_iter().filter_map(|collision| {
        let told = sentence(&collision, cockpit.read(cx), columns, window, cx)?;
        let is_open = open == Some(collision.both);
        let collision = Rc::new(collision);
        let files = collision.files.iter().enumerate();
        let files = files.map(|(at, met)| What::File(at, met.clone()));
        let rest = collision.files.len().saturating_sub(FILES_AT_ONCE);
        let details = files
            .take(FILES_AT_ONCE)
            .chain((rest > 0).then_some(What::MoreFiles(rest)))
            .chain([What::Acts]);
        let whole = [What::Line(told, is_open)].into_iter();
        let whole = whole.chain(details.filter(|_| is_open));
        let pieces = whole.map(|what| Piece {
            collision: Rc::clone(&collision),
            what,
        });
        Some(pieces.collect())
    });
    told.collect()
}

impl Piece {
    pub(super) fn both(&self) -> Both {
        self.collision.both
    }

    pub(super) fn part(&self) -> Part {
        match &self.what {
            What::Line(..) => Part::Line,
            What::File(at, _) => Part::File(*at),
            What::MoreFiles(_) => Part::MoreFiles,
            What::Acts => Part::Acts,
        }
    }

    pub(super) fn spot(&self) -> Option<Spot> {
        matches!(self.what, What::Line(..)).then(|| Spot::Collision(self.both()))
    }

    pub(super) fn joint(&self) -> Joint {
        match &self.what {
            What::Line(_, true) => Joint::Top,
            What::Line(_, false) => Joint::Alone,
            What::File(..) | What::MoreFiles(_) => Joint::Middle,
            What::Acts => Joint::Bottom,
        }
    }

    pub(super) fn room(&self) -> Pixels {
        match &self.what {
            What::Line(told, _) => {
                size::ROW_LG.px() + size::BODY_LINE.px() * told.lines.saturating_sub(1) as f32
            }
            What::File(..) | What::MoreFiles(_) => size::ROW_SM.px(),
            What::Acts => size::ROW_XL.px(),
        }
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        match &self.what {
            What::Line(told, is_open) => self.line(told, *is_open, keys, window, cx),
            What::File(_, met) => self.sheeted(self.file(met, cx), cx),
            What::MoreFiles(rest) => {
                let more = self.inside(cx).child(say::home::more(*rest));
                self.sheeted(more.into_any_element(), cx)
            }
            What::Acts => self.sheeted(self.acts(cockpit, keys, cx), cx),
        }
    }

    fn line(
        &self,
        told: &Told,
        is_open: bool,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (both, spot) = (self.both(), Spot::Collision(self.both()));
        let state = opened(window, cx);
        let press = move |_: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| {
                state.0 = (!is_open).then_some(both);
                cx.notify();
            });
        };
        let quiet = cx.theme().muted_foreground;
        let icon = match self.collision.ground {
            Collides::OneFolder => IconName::UsersRound,
            Collides::TwoCopies => IconName::GitMergeConflict,
        };
        let chevron = match is_open {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        };
        let lines = told.lines;
        let told = told.words.clone();
        let words = div()
            .min_w_0()
            .map(|words| match lines {
                1 => words.truncate(),
                lines => words.line_clamp(lines),
            })
            .child(told.clone())
            .test_text(told.clone());
        let row = h_flex().id(ids::collision(both)).size_full();
        let row = keys
            .walkable(row, spot, told.clone(), press, cx)
            .cursor_pointer()
            .aria_expanded(is_open)
            .type_body()
            .text_color(quiet)
            .child(sign(inline_icon(icon)))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(space::S1)
                    .child(words)
                    .child(inline_icon(chevron).flex_none().text_color(fill::idle(cx))),
            )
            .test_support()
            .map(|row| keys.stop(spot, row, cx));
        let frame = ids::collision_line(both);
        part_frame(frame, self.joint(), self.room(), keys, spot, window, cx)
            .child(row)
            .into_any_element()
    }

    fn sheeted(&self, inside: AnyElement, cx: &App) -> AnyElement {
        on_a_sheet(self.joint(), inside, cx).into_any_element()
    }

    fn inside(&self, cx: &App) -> Div {
        h_flex()
            .w_full()
            .max_w(sheet::MEASURE)
            .h(self.room())
            .pl(home::SIGNS)
            .pr(space::S1)
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
    }

    fn file(&self, met: &Met, cx: &App) -> AnyElement {
        let (folder, name) = split_path(&met.path);
        let folder = folder.trim_end_matches('/').to_owned();
        let places = match (self.collision.ground, met.places) {
            (Collides::OneFolder, _) => None,
            (Collides::TwoCopies, 0) => Some(say::collide::other_places().to_owned()),
            (Collides::TwoCopies, places) => {
                Some(say::collide::places_will_collide(places as usize))
            }
        };
        let name = div()
            .flex_none()
            .max_w(relative(home::FILE_SHARE))
            .truncate()
            .type_body()
            .text_color(cx.theme().foreground)
            .child(name.to_owned());
        let folder = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_ellipsis_start()
            .child(folder);
        let places = places.map(|places| {
            div()
                .flex_none()
                .tabular()
                .text_color(fill::idle(cx))
                .child(places)
        });
        self.inside(cx)
            .id(ids::collision_file(self.both(), &met.path))
            .child(name)
            .child(folder)
            .children(places)
            .test_support()
            .into_any_element()
    }

    fn acts(&self, cockpit: &Entity<Cockpit>, keys: &Keys, cx: &App) -> AnyElement {
        let both = self.both();
        let is_here = keys.is_here(Spot::Collision(both), cx);
        let (ink, quiet) = (cx.theme().foreground, cx.theme().muted_foreground);
        let (opens, warns, hides) = (cockpit.clone(), cockpit.clone(), cockpit.clone());
        let (warned, hidden) = (Rc::clone(&self.collision), Rc::clone(&self.collision));
        let open = Button::new(ids::collision_open(both))
            .label(say::collide::open_both())
            .tooltip(say::collide::open_both_puts())
            .word(ink, cx)
            .on_click(move |_, _, cx| {
                opens.update(cx, |cockpit, cx| cockpit.open_both(both, cx));
            });
        let warn = Button::new(ids::collision_warn(both))
            .label(say::collide::warn_both())
            .tooltip(say::collide::warn_both_puts())
            .word(ink, cx)
            .on_click(move |_, _, cx| {
                warns.update(cx, |cockpit, cx| cockpit.warn_both(&warned, cx));
            });
        let hide = Button::new(ids::collision_hide(both))
            .label(say::collide::put_away())
            .word(quiet, cx)
            .on_click(move |_, _, cx| {
                hides.update(cx, |cockpit, cx| cockpit.hides_collision(&hidden, cx));
            });
        let words = [warn, open, hide].map(|button| button.tab_stop(is_here));
        self.inside(cx)
            .child(h_flex().ml(-press::PAD).children(words))
            .into_any_element()
    }
}
