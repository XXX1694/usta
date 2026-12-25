use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::SessionId;
use ade_git::FileDiff;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, ListAlignment, ListOffset, ListState, Pixels, div, px};

use super::Target;
use super::index::index;
use crate::cockpit::GitView;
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

pub(in crate::panel) struct Shelf {
    rows: ListState,
    shown: Option<(SessionId, Shown)>,
    over_the_first: Pixels,
    contents: Vec<u64>,
    shapes: Vec<u64>,
}

impl Shelf {
    pub(super) fn new() -> Self {
        Self {
            rows: ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW),
            shown: None,
            over_the_first: Pixels::ZERO,
            contents: Vec::new(),
            shapes: Vec::new(),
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

    fn follow(&mut self, session: SessionId, shown: Shown, shape: impl Fn(&str, u64) -> u64) {
        let known = self.shown.as_ref().filter(|(known, _)| *known == session);
        let unchanged = known.is_some_and(|(_, known)| known.is(&shown));
        let continues = known.is_some_and(|(_, known)| known.is_a_review() == shown.is_a_review());
        if !unchanged {
            self.contents = shown.contents();
        }
        let shapes: Vec<u64> = self
            .contents
            .iter()
            .enumerate()
            .map(|(at, content)| shape(shown.path(at).unwrap_or_default(), *content))
            .collect();
        if continues {
            let kept = self.shapes.len().min(shapes.len());
            for at in 0..kept {
                if self.shapes[at] != shapes[at] {
                    self.rows.remeasure_items(at..at + 1);
                }
            }
            if self.shapes.len() != shapes.len() {
                self.rows
                    .splice(kept..self.shapes.len(), shapes.len() - kept);
            }
        } else {
            self.rows.reset(shapes.len());
        }
        self.shapes = shapes;
        self.shown = Some((session, shown));
    }
}

impl Panel {
    pub(in crate::panel) fn follow_files(&mut self, session: SessionId, shown: Shown) {
        let split = self.shows_split();
        let target = self.review.target.clone();
        let viewed = &self.viewed;
        let index = self.index_rows(session, &shown);
        let first = shown.path(0).map(ToOwned::to_owned);
        let shape = |path: &str, content: u64| {
            let over = (first.as_deref() == Some(path)).then_some(index);
            let seen = viewed.get(&(session, path.to_owned())) == Some(&content);
            let commented = target
                .as_ref()
                .filter(|target| target.session == session && target.path == path)
                .map(|Target { line, removed, .. }| (*line, *removed));
            content_mark((content, seen, split, commented, over))
        };
        self.review.shelf.follow(session, shown, shape);
        self.review.shelf.over_the_first = self.height_of_the_index();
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

    pub(super) fn file_row(&mut self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some((session, shown)) = self.review.shelf.shown.clone() else {
            return div().into_any_element();
        };
        let content = self.review.shelf.contents.get(at).copied();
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
                    let contents = self.review.shelf.contents();
                    let index = (at == 0).then(|| index(self, session, view, contents, cx));
                    match index.flatten() {
                        Some(index) => v_flex()
                            .w_full()
                            .child(index)
                            .child(file)
                            .into_any_element(),
                        None => file,
                    }
                }
                None => div().into_any_element(),
            },
            (Shown::Edits(files), Some(content)) => match files.get(at) {
                Some(file) => super::timeline::file_section(self, session, at, file, content, cx),
                None => div().into_any_element(),
            },
            (_, None) => div().into_any_element(),
        }
    }
}
