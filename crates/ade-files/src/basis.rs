use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::form::{Encoding, Ends, Form};
use crate::kept::Kept;
use crate::meet::{Meeting, meet};
use crate::open::Opened;
use crate::stamp::Stamp;

#[derive(Clone, Debug)]
pub struct Basis {
    pub text: Arc<str>,
    pub form: Form,
    pub stamp: Stamp,
    is_ours: bool,
    before: Option<Arc<str>>,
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
    pub saved_text: SavedText,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedText {
    Stands,
    Kept,
    OnlyHere,
}

impl Basis {
    pub fn found(opened: &Opened) -> Self {
        Self {
            text: opened.text.clone(),
            form: opened.form,
            stamp: opened.stamp.clone(),
            is_ours: false,
            before: None,
        }
    }

    pub fn saved(&self, text: Arc<str>, stamp: Stamp) -> Self {
        Self {
            text,
            form: self.form,
            stamp,
            is_ours: true,
            before: Some(self.text.clone()),
        }
    }

    pub fn is_ours(&self) -> bool {
        self.is_ours
    }

    pub fn meets(&self, path: &Path, ours: &str, now: &Opened, kept: &Kept) -> Met {
        Met {
            meeting: meet(&self.text, ours, &now.text),
            saved_text: self.what_became_of_it(path, now, kept),
        }
    }

    pub fn meets_late(&self, ours: &str, late: &Opened) -> Option<Meeting> {
        Some(meet(self.before.as_ref()?, ours, &late.text))
    }

    fn what_became_of_it(&self, path: &Path, now: &Opened, kept: &Kept) -> SavedText {
        let before = self.before.as_deref().filter(|_| self.is_ours);
        let is_taken = before.is_some_and(|before| takes_back(before, &self.text, &now.text));
        if !is_taken {
            return SavedText::Stands;
        }
        let bytes = self.form.written(&self.text, &[]);
        match bytes.is_ok_and(|bytes| kept.keep(path, &bytes).unwrap_or(false)) {
            true => SavedText::Kept,
            false => SavedText::OnlyHere,
        }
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
        }
    }
}

fn takes_back(before: &str, saved: &str, now: &str) -> bool {
    let mut lines: HashMap<&str, [usize; 3]> = HashMap::new();
    for (at, text) in [before, saved, now].into_iter().enumerate() {
        for line in text
            .lines()
            .filter(|line| line.contains(char::is_alphanumeric))
        {
            lines.entry(line).or_default()[at] += 1;
        }
    }
    let is_undone = |[before, saved, now]: &[usize; 3]| {
        (saved > before && now < saved) || (saved < before && now > saved)
    };
    lines.values().any(is_undone)
}
