use std::cell::Cell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use ade_core::SessionId;
use gpui_kit::{FocusHandle, Pixels};

use super::album::Album;
use crate::carried::Failed;
use crate::motion::turned_at;
use crate::tokens::motion::{LEAVES, WORDS_GO};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Stands {
    Coming {
        is_late: bool,
    },
    Here(PathBuf),
    Lost {
        why: Failed,
        holds_the_message: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Copied {
    pub(super) board: String,
    pub(super) written: isize,
}

pub(super) struct Piece {
    pub(super) id: u64,
    pub(super) stands: Stands,
    pub(super) source: Option<PathBuf>,
    pub(super) read_from: Option<Copied>,
    pub(super) since: Option<Instant>,
    pub(super) gone: Option<Instant>,
    pub(super) focus: FocusHandle,
}

#[derive(Clone)]
pub(super) struct Landing {
    pub(super) title: &'static str,
    pub(super) note: String,
    pub(super) is_over: bool,
    pub(super) since: Option<Instant>,
}

#[derive(Default)]
pub(in crate::session) struct Shelf {
    pub(super) places: HashMap<SessionId, Vec<Piece>>,
    pub(super) next: u64,
    pub(super) of: Option<SessionId>,
    pub(super) is_open: bool,
    pub(super) since: Option<Instant>,
    pub(super) landing: Option<Landing>,
    pub(super) promised: HashMap<SessionId, bool>,
    pub(super) tall: Rc<Cell<Option<Pixels>>>,
    pub(in crate::session) album: Album,
}

impl Piece {
    pub(super) fn is_there(&self) -> bool {
        self.gone.is_none()
    }

    pub(super) fn shows(&self) -> Option<&Path> {
        match &self.stands {
            Stands::Here(path) => Some(path),
            _ => None,
        }
    }

    pub(super) fn is_made_of(&self, path: &Path) -> bool {
        self.is_there() && (self.shows() == Some(path) || self.source.as_deref() == Some(path))
    }

    pub(super) fn is_coming(&self) -> bool {
        self.is_there() && matches!(self.stands, Stands::Coming { .. })
    }

    pub(super) fn file(&self) -> Option<&Path> {
        self.shows().filter(|_| self.is_there())
    }
}

impl Shelf {
    pub(super) fn pieces(&self, session: SessionId) -> &[Piece] {
        self.places.get(&session).map_or(&[], Vec::as_slice)
    }

    pub(in crate::session) fn files(&self, session: SessionId) -> Vec<PathBuf> {
        let pieces = self.pieces(session).iter();
        pieces
            .filter_map(Piece::file)
            .map(Path::to_path_buf)
            .collect()
    }

    pub(in crate::session) fn waits(&self, session: SessionId) -> bool {
        self.pieces(session).iter().any(Piece::is_coming)
    }

    pub(in crate::session) fn is_landed_on(&self) -> bool {
        self.landing.as_ref().is_some_and(|landing| landing.is_over)
    }

    pub(super) fn is_reading(&self, session: SessionId, copied: &Copied) -> bool {
        let mut pieces = self.pieces(session).iter();
        pieces.any(|piece| piece.is_coming() && piece.read_from.as_ref() == Some(copied))
    }

    pub(super) fn piece_mut(&mut self, session: SessionId, piece: u64) -> Option<&mut Piece> {
        let pieces = self.places.get_mut(&session)?;
        pieces.iter_mut().find(|known| known.id == piece)
    }

    pub(super) fn holds_anything(&self, session: SessionId) -> bool {
        self.pieces(session).iter().any(Piece::is_there)
    }

    pub(in crate::session) fn forget(&mut self, session: SessionId) {
        self.places.remove(&session);
        self.promised.remove(&session);
    }

    pub(in crate::session) fn is_promised(&self, session: SessionId) -> bool {
        self.promised.contains_key(&session)
    }

    pub(in crate::session) fn take_the_promise_back(&mut self, session: SessionId) {
        self.promised.remove(&session);
    }

    pub(super) fn turn(&mut self, session: SessionId, now: Instant) {
        for pieces in self.places.values_mut() {
            pieces.retain(|piece| {
                let gone = piece.gone.map(|gone| now.saturating_duration_since(gone));
                gone.is_none_or(|gone| gone < LEAVES)
            });
        }
        self.places.retain(|_, pieces| !pieces.is_empty());
        let stands_alone = !self.holds_anything(session);
        let rests = if stands_alone { LEAVES } else { WORDS_GO };
        let landing = self.landing.as_ref();
        let is_over = landing.is_some_and(|landing| landing.is_over);
        let has_left = landing.is_some_and(|landing| {
            let since = landing
                .since
                .map(|since| now.saturating_duration_since(since));
            !landing.is_over && since.is_none_or(|since| since >= rests)
        });
        if has_left {
            self.landing = None;
        }
        let is_open = is_over || self.holds_anything(session);
        if self.of.replace(session) != Some(session) {
            (self.is_open, self.since) = (is_open, None);
            self.tall = Rc::default();
        } else if self.is_open != is_open {
            self.since = Some(turned_at(is_open, self.since, now));
            self.is_open = is_open;
        }
    }
}
