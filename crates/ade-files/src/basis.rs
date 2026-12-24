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
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Told {
    pub(crate) stamp: Stamp,
    bom: bool,
    ends: Ends,
    is_ours: bool,
}

impl Basis {
    pub fn found(opened: &Opened) -> Self {
        Self {
            text: opened.text.clone(),
            form: opened.form,
            stamp: opened.stamp.clone(),
            is_ours: false,
        }
    }

    pub fn saved(text: Arc<str>, form: Form, stamp: Stamp) -> Self {
        Self {
            text,
            form,
            stamp,
            is_ours: true,
        }
    }

    pub fn is_ours(&self) -> bool {
        self.is_ours
    }

    pub fn meets(&self, path: &Path, ours: &str, now: &Opened, kept: &Kept) -> Meeting {
        if self.is_ours
            && !now.stamp.same_text(&self.stamp)
            && let Ok(bytes) = self.form.written(&self.text, &[])
        {
            kept.keep(path, &bytes).ok();
        }
        meet(&self.text, ours, &now.text)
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
        }
    }
}
