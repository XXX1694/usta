use std::fs::{File, OpenOptions};
use std::io;
use std::os::unix::fs::FileExt as _;

use super::exchange::onto_the_disk;
use super::{Job, Refused};
use crate::kept::Kept;
use crate::open::{Found, read_from};
use crate::stamp::Stamp;

pub(super) fn write(job: &Job<'_>, kept: &Kept) -> Result<Stamp, Refused> {
    let file = OpenOptions::new().read(true).write(true).open(job.target)?;
    let writing = kept.writing_in_place(job.target, job.before, &job.sum)?;
    if !read_from(&file)?.stamp.same_text(&job.before.stamp) {
        writing.ends();
        return Err(Refused::Changed(Box::new(Found::Missing)));
    }
    if let Err(error) = overwrite(&file, job.bytes) {
        if overwrite(&file, &job.before.bytes).is_ok() {
            writing.ends();
        }
        return Err(error.into());
    }
    writing.ends();
    let written = read_from(&file)?.stamp;
    if *written.sum() == job.sum {
        return Ok(written);
    }
    Ok(Stamp::new(job.bytes, written.mode(), None))
}

pub(crate) fn overwrite(file: &File, bytes: &[u8]) -> io::Result<()> {
    let before = file.metadata()?.len();
    let over = bytes
        .len()
        .min(usize::try_from(before).unwrap_or(usize::MAX));
    if let Err(error) = file.write_all_at(&bytes[over..], before) {
        file.set_len(before)?;
        return Err(error);
    }
    file.write_all_at(&bytes[..over], 0)?;
    file.set_len(bytes.len() as u64)?;
    onto_the_disk(file)
}
