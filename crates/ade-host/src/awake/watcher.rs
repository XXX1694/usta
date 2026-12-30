use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use super::lid::{Given, Lid, watches_the_lid};
use crate::parent::{Watched, Worker, stays_until, watches_beside};

pub async fn watches_with_the_lid(
    program: &Path,
    words: &[OsString],
    is_ready: impl FnOnce(),
    (folder, lid): (&Path, &mut dyn Lid),
    now: impl Fn() -> SystemTime,
    lets_others_in: impl FnOnce(),
) -> io::Result<Watched> {
    let sees = |worker| {
        watches_the_lid(folder, &mut *lid, worker, now());
    };
    let watched = watches_beside(program, words, is_ready, sees).await?;
    lets_others_in();
    let is_settled = || {
        let given = watches_the_lid(folder, &mut *lid, Worker::Lives, now());
        matches!(given, Given::NothingWasHeld | Given::Back)
    };
    stays_until(is_settled).await?;
    Ok(watched)
}
