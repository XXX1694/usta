use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::form::{Encoding, Ends, Form};
use crate::kept::Kept;
use crate::meet::{Meeting, gone, meet};
use crate::open::Opened;
use crate::stamp::Stamp;

#[derive(Clone, Debug)]
pub struct Basis {
    pub text: Arc<str>,
    pub form: Form,
    pub stamp: Stamp,
    is_ours: bool,
    before: Option<Arc<str>>,
    by_others: Option<Arc<str>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Told {
    pub(crate) stamp: Stamp,
    bom: bool,
    ends: Ends,
    is_ours: bool,
}

#[derive(Debug)]
pub struct Met {
    pub meeting: Meeting,
    pub overwritten: Option<Overwritten>,
}

#[derive(Debug)]
pub struct Overwritten {
    pub places: Vec<WrittenOver>,
    pub is_kept: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenOver {
    pub now: Range<usize>,
    pub mine: String,
    pub is_as_before: bool,
}

impl Basis {
    pub fn found(opened: &Opened) -> Self {
        Self {
            text: opened.text.clone(),
            form: opened.form,
            stamp: opened.stamp.clone(),
            is_ours: false,
            before: None,
            by_others: Some(opened.text.clone()),
        }
    }

    pub fn before_a_merge(opened: &Opened, text: Arc<str>) -> Self {
        Self {
            stamp: Stamp::new(text.as_bytes(), opened.stamp.mode(), None),
            form: opened.form,
            text,
            is_ours: false,
            before: None,
            by_others: None,
        }
    }

    pub fn saved(&self, text: Arc<str>, stamp: Stamp) -> Self {
        Self {
            text,
            form: self.form,
            stamp,
            is_ours: true,
            before: Some(self.text.clone()),
            by_others: self.by_others.clone(),
        }
    }

    pub fn is_ours(&self) -> bool {
        self.is_ours
    }

    pub fn meets(&self, path: &Path, ours: &str, now: &Opened, kept: &Kept) -> Met {
        Met {
            meeting: meet(&self.text, ours, &now.text),
            overwritten: self.overwritten(path, now, kept),
        }
    }

    pub fn meets_late(&self, ours: &str, late: &Opened) -> Option<Meeting> {
        Some(meet(self.before.as_ref()?, ours, &late.text))
    }

    fn overwritten(&self, path: &Path, now: &Opened, kept: &Kept) -> Option<Overwritten> {
        let earlier = [&self.by_others, &self.before].into_iter().flatten();
        let mut places = earlier
            .filter(|_| self.is_ours)
            .map(|earlier| gone(earlier, &self.text, &now.text));
        let places = places.find(|places| !places.is_empty())?;
        let places = places.into_iter().map(|over| WrittenOver {
            now: over.place.theirs,
            mine: self.text[over.place.ours].to_owned(),
            is_as_before: over.is_as_before,
        });
        Some(Overwritten {
            places: places.collect(),
            is_kept: self.puts_aside(path, &self.text, kept),
        })
    }

    pub fn puts_aside(&self, path: &Path, text: &str, kept: &Kept) -> bool {
        let bytes = self.form.written(text, &[]);
        bytes.is_ok_and(|bytes| kept.keep(path, &bytes).unwrap_or(false))
    }

    pub(crate) fn told(&self) -> Told {
        Told {
            stamp: self.stamp.clone(),
            bom: self.form.bom,
            ends: self.form.ends,
            is_ours: self.is_ours,
        }
    }

    pub(crate) fn again(told: Told, text: String) -> Self {
        Self {
            text: text.into(),
            form: Form {
                encoding: Encoding::Utf8,
                bom: told.bom,
                ends: told.ends,
            },
            stamp: told.stamp,
            is_ours: told.is_ours,
            before: None,
            by_others: None,
        }
    }
}
