use std::fs::File;
use std::io::{self, Seek as _, SeekFrom};
use std::path::Path;
use std::time::Duration;

use crate::form::Form;
use crate::open::{Access, Opened, read_from};
use crate::stamp::Sum;

#[derive(Debug)]
pub struct Taken {
    file: File,
    sum: Sum,
}

impl Taken {
    pub const LOOK_AGAIN_AFTER: Duration = Duration::from_secs(1);

    pub(crate) fn hold(path: &Path, sum: Sum) -> io::Result<Self> {
        let file = File::open(path)?;
        Ok(Self { file, sum })
    }

    pub fn late(&self) -> io::Result<Option<Opened>> {
        (&self.file).seek(SeekFrom::Start(0))?;
        let raw = read_from(&self.file)?;
        if *raw.stamp.sum() == self.sum {
            return Ok(None);
        }
        let (text, form) = Form::read(&raw.bytes);
        Ok(Some(Opened {
            text: text.into(),
            form,
            stamp: raw.stamp,
            access: Access::Free,
            leads_to: None,
        }))
    }
}
