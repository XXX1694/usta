use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use crate::cockpit::GitView;
use crate::panel::content_mark;
use crate::panel::outputs::FileView;

#[derive(Clone)]
pub(in crate::panel) enum Shown {
    Review(Arc<GitView>),
    Edits(Rc<Vec<Rc<FileView>>>),
}

impl Shown {
    pub(super) fn is(&self, other: &Shown) -> bool {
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

    pub(super) fn is_a_review(&self) -> bool {
        matches!(self, Shown::Review(_))
    }

    pub(super) fn contents(&self) -> Vec<u64> {
        match self {
            Shown::Review(view) => view
                .files
                .iter()
                .map(|file| content_mark((&file.hunks, file.binary, file.too_large, file.not_here)))
                .collect(),
            Shown::Edits(files) => files
                .iter()
                .map(|file| content_mark(file.weight()))
                .collect(),
        }
    }

    pub(super) fn names(&self) -> Vec<u64> {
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
