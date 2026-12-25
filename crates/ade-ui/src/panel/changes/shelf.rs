use std::mem::replace;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use ade_core::SessionId;
use ade_git::FileDiff;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, ListAlignment, ListOffset, ListState, Pixels, Window, div, px,
};

use super::Target;
use super::came::Came;
use crate::cockpit::GitView;
use crate::motion::now;
use crate::panel::outputs::FileView;
use crate::panel::{Panel, content_mark};
use crate::theme::layout;
use crate::tokens::size;

#[derive(Clone)]
pub(in crate::panel) enum Shown {
    Review(Arc<GitView>),
    Edits(Rc<Vec<Rc<FileView>>>),
}

impl Shown {
    fn is(&self, other: &Shown) -> bool {
        match (self, other) {
            (Shown::Review(known), Shown::Review(now)) => Arc::ptr_eq(known, now),
            (Shown::Edits(known), Shown::Edits(now)) => Rc::ptr_eq(known, now),
            _ => false,
        }
    }

    pub(super) fn root(&self) -> Option<&Path> {
        match self {
            Shown::Review(view) => Some(&view.snapshot.root),
            Shown::Edits(_) => None,
        }
    }

    fn is_a_review(&self) -> bool {
        matches!(self, Shown::Review(_))
    }

    fn contents(&self) -> Vec<u64> {
        match self {
            Shown::Review(view) => view
                .files
                .iter()
                .map(|file| content_mark((&file.hunks, file.binary, file.too_large)))
                .collect(),
            Shown::Edits(files) => files
                .iter()
                .map(|file| content_mark(file.weight()))
                .collect(),
        }
    }

    fn names(&self) -> Vec<u64> {
        match self {
            Shown::Review(view) => {
                let files = view.files.iter();
                files.map(|file| content_mark(&file.path)).collect()
            }
            Shown::Edits(files) => files.iter().map(|file| content_mark(&file.path)).collect(),
        }
    }

    pub(super) fn path(&self, at: usize) -> Option<&str> {
        match self {
            Shown::Review(view) => view.files.get(at).map(|file| file.path.as_str()),
            Shown::Edits(files) => files.get(at).map(|file| file.path.as_str()),
        }
    }
}

#[derive(Clone)]
pub(super) struct Drawn {
    view: Arc<GitView>,
    at: usize,
}

impl Drawn {
    pub(super) fn place(&self) -> usize {
        self.at
    }

    pub(super) fn is_first(&self) -> bool {
        self.at == 0
    }

    pub(super) fn file(&self) -> Option<FileDiff> {
        self.view.files.get(self.at).cloned()
    }
}

fn kept_ends(was: &[u64], now: &[u64]) -> (usize, usize) {
    let same = |(was, now): &(&u64, &u64)| was == now;
    let ahead = was.iter().zip(now).take_while(same).count();
    let room = was.len().min(now.len()) - ahead;
    let ends = was.iter().rev().zip(now.iter().rev());
    (ahead, ends.take(room).take_while(same).count())
}

pub(in crate::panel) struct Shelf {
    rows: ListState,
    shown: Option<(SessionId, Shown)>,
    over_the_first: Pixels,
    names: Vec<u64>,
    contents: Vec<u64>,
    shapes: Vec<u64>,
    came: Came,
}

impl Shelf {
    pub(super) fn new() -> Self {
        Self {
            rows: ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW),
            shown: None,
            over_the_first: Pixels::ZERO,
            names: Vec::new(),
            contents: Vec::new(),
            shapes: Vec::new(),
            came: Came::default(),
        }
    }

    pub(super) fn shown(&self) -> Option<&(SessionId, Shown)> {
        self.shown.as_ref()
    }

    pub(super) fn contents(&self) -> &[u64] {
        &self.contents
    }

    pub(super) fn rows(&self) -> &ListState {
        &self.rows
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        if self
            .shown
            .as_ref()
            .is_some_and(|(known, _)| *known == session)
        {
            self.shown = None;
            self.names.clear();
            self.contents.clear();
            self.shapes.clear();
            self.rows.reset(0);
        }
    }

    pub(super) fn lead_to(&self, path: &str) {
        let Some((_, shown)) = &self.shown else {
            return;
        };
        let at = (0..self.contents.len()).find(|at| shown.path(*at) == Some(path));
        if let Some(at) = at {
            self.lead_to_the_file(at);
        }
    }

    pub(super) fn lead_to_the_file(&self, item_ix: usize) {
        let offset_in_item = match item_ix {
            0 => self.over_the_first,
            _ => Pixels::ZERO,
        };
        self.rows.scroll_to(ListOffset {
            item_ix,
            offset_in_item,
        });
    }

    pub(super) fn fold_at_the_top(&self, path: &str) {
        let at = self.rows.logical_scroll_top().item_ix;
        let shown = self.shown.as_ref().and_then(|(_, shown)| shown.path(at));
        if shown == Some(path) {
            self.lead_to_the_file(at);
        }
    }

    fn follow(
        &mut self,
        (session, now): (SessionId, Instant),
        shown: Shown,
        shape: impl Fn(&str, u64) -> u64,
    ) {
        let known = self.shown.as_ref().filter(|(known, _)| *known == session);
        let unchanged = known.is_some_and(|(_, known)| known.is(&shown));
        let continues = known.is_some_and(|(_, known)| known.is_a_review() == shown.is_a_review());
        if !unchanged {
            self.contents = shown.contents();
        }
        let names = match unchanged {
            true => self.names.clone(),
            false => shown.names(),
        };
        let shapes: Vec<u64> = self
            .contents
            .iter()
            .enumerate()
            .map(|(at, content)| shape(shown.path(at).unwrap_or_default(), *content))
            .collect();
        match continues {
            true => self.came.sees(&self.names, &names, now),
            false => self.came.forget(),
        }
        let opens =
            |(shape, name): (u64, &u64)| content_mark((shape, self.came.passed(*name, now)));
        let shapes: Vec<u64> = shapes.into_iter().zip(&names).map(opens).collect();
        if continues {
            let (was, now) = (self.names.len(), names.len());
            let (ahead, behind) = kept_ends(&self.names, &names);
            if ahead + behind < was.max(now) {
                self.gives_room(ahead..was - behind, now - ahead - behind);
            }
            for (at, shape) in shapes.iter().enumerate() {
                let before = match at < ahead {
                    true => Some(at),
                    false => (at + behind >= now).then(|| at + was - now),
                };
                if before.is_some_and(|before| self.shapes.get(before) != Some(shape)) {
                    self.rows.remeasure_items(at..at + 1);
                }
            }
        } else {
            self.rows.reset(shapes.len());
        }
        self.names = names;
        self.shapes = shapes;
        self.shown = Some((session, shown));
    }

    fn gives_room(&self, gone: Range<usize>, came: usize) {
        let top = self.rows.logical_scroll_top();
        let begins = gone.start == 0 && top.item_ix == 0;
        self.rows.splice(gone, came);
        if !begins {
            return;
        }
        if top.offset_in_item <= self.over_the_first {
            self.rows.scroll_to(top);
            return;
        }
        let item_ix = self.rows.logical_scroll_top().item_ix;
        if item_ix > 0 {
            self.rows.scroll_to(ListOffset {
                item_ix,
                offset_in_item: top.offset_in_item - self.over_the_first,
            });
        }
    }

    fn wears(&mut self, over: Pixels) {
        let was = replace(&mut self.over_the_first, over);
        let top = self.rows.logical_scroll_top();
        if over != was && top.item_ix == 0 && top.offset_in_item > was {
            self.rows.scroll_to(ListOffset {
                offset_in_item: top.offset_in_item + over - was,
                ..top
            });
        }
    }
}

impl Panel {
    pub(in crate::panel) fn follow_files(&mut self, session: SessionId, shown: Shown, cx: &App) {
        let split = self.shows_split();
        let target = self.review.target.clone();
        let viewed = &self.viewed;
        let index = self.index_rows(session, &shown);
        let opening = f32::from(self.height_of_the_opening()).to_bits();
        let first = shown.path(0).map(ToOwned::to_owned);
        let at = now(cx);
        let shape = |path: &str, content: u64| {
            let over = (first.as_deref() == Some(path)).then_some((index, opening));
            let seen = viewed.get(&(session, path.to_owned())) == Some(&content);
            let commented = target
                .as_ref()
                .filter(|target| target.session == session && target.path == path)
                .map(|Target { line, removed, .. }| (*line, *removed));
            let folds = self.review.glides.fold_mark(session, path, at);
            content_mark((content, seen, split, commented, over, folds))
        };
        self.review.shelf.follow((session, at), shown, shape);
        let over = self.height_over_the_files();
        self.review.shelf.wears(over);
    }

    pub(super) fn viewed_files(&self) -> usize {
        let shelf = &self.review.shelf;
        let Some((session, shown)) = &shelf.shown else {
            return 0;
        };
        shelf
            .contents
            .iter()
            .enumerate()
            .filter(|(at, content)| {
                shown
                    .path(*at)
                    .is_some_and(|path| self.is_viewed(*session, path, **content))
            })
            .count()
    }

    pub(super) fn pinned_file(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let shelf = &self.review.shelf;
        let (session, shown) = shelf.shown.as_ref()?;
        let top = shelf.rows.logical_scroll_top();
        let at = top.item_ix;
        let over = match at {
            0 => shelf.over_the_first,
            _ => Pixels::ZERO,
        };
        if top.offset_in_item <= over + layout::HAIRLINE {
            return None;
        }
        let content = *shelf.contents.get(at)?;
        let room = shelf.rows.viewport_bounds().top() + size::ROW_XL;
        let shift = shelf
            .rows
            .bounds_for_item(at + 1)
            .map_or(px(0.), |next| (next.top() - room).min(px(0.)));
        Some(match shown {
            Shown::Review(view) => {
                let drawn = Drawn {
                    view: Arc::clone(view),
                    at,
                };
                let file = view.files.get(at)?;
                super::file::pinned(self, *session, &drawn, file, content, shift, cx)
            }
            Shown::Edits(files) => {
                let file = files.get(at)?;
                super::timeline::pinned(self, *session, at, file, content, shift, cx)
            }
        })
    }

    pub(super) fn file_row(
        &mut self,
        at: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some((session, shown)) = self.review.shelf.shown.clone() else {
            return div().into_any_element();
        };
        let content = self.review.shelf.contents.get(at).copied();
        let shelf = &self.review.shelf;
        let opens = |file: AnyElement| shelf.came.opens(shelf.names.get(at), file, window, cx);
        match (&shown, content) {
            (Shown::Review(view), Some(content)) => match view.files.get(at) {
                Some(file) => {
                    let busy = self.cockpit.read(cx).git_busy(session);
                    let drawn = Drawn {
                        view: view.clone(),
                        at,
                    };
                    let file =
                        super::file::file_section(self, session, &drawn, file, content, busy, cx);
                    let file = opens(file);
                    match at {
                        0 => v_flex()
                            .w_full()
                            .child(self.over_the_files(session, view, cx))
                            .child(file)
                            .into_any_element(),
                        _ => file,
                    }
                }
                None => div().into_any_element(),
            },
            (Shown::Edits(files), Some(content)) => match files.get(at) {
                Some(file) => opens(super::timeline::file_section(
                    self, session, at, file, content, cx,
                )),
                None => div().into_any_element(),
            },
            (_, None) => div().into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::kept_ends;

    #[test]
    fn files_that_stay_are_found_from_both_ends() {
        assert_eq!(kept_ends(&[], &[1, 2]), (0, 0));
        assert_eq!(kept_ends(&[1, 2], &[1, 2]), (2, 0));
        assert_eq!(kept_ends(&[1, 2], &[1, 2, 3]), (2, 0));
        assert_eq!(kept_ends(&[1, 3], &[1, 2, 3]), (1, 1));
        assert_eq!(kept_ends(&[2, 3], &[1, 2, 3]), (0, 2));
        assert_eq!(kept_ends(&[1, 2, 3], &[1, 3]), (1, 1));
        assert_eq!(kept_ends(&[1, 1], &[1, 1, 1]), (2, 0));
    }
}
