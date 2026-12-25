use std::fs::{self, File, Metadata, OpenOptions, Permissions};
use std::hash::{BuildHasher as _, Hasher as _, RandomState};
use std::io::{self, ErrorKind, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::{Job, Refused, Saved, Staged, Way, system};
use crate::flush;
use crate::kept::{Kept, Subject};
use crate::open::{Found, Raw, is_missing, read};
use crate::stamp::{Seen, Stamp, sum};
use crate::taken::Taken;

const TAG: &str = ".usta-";
const SECOND_FORK: &str = "..namedfork/rsrc";
const DICE: usize = 8;
const LONGEST_NAME: usize = 255;
const ONLY_MINE: u32 = 0o600;
const AS_USUAL: u32 = 0o666;
const RIGHTS: u32 = 0o7777;
const MOST_EXCHANGES: usize = 16;

struct Fresh {
    path: PathBuf,
    file: File,
}

impl Fresh {
    fn create(path: PathBuf, mode: u32) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(&path)?;
        Ok(Self { path, file })
    }

    fn stamp(&self, bytes: &[u8], ready: Seen) -> io::Result<Stamp> {
        let known = self.file.metadata()?;
        let seen = Some(Seen::of(&known)).filter(|now| now.same_writing(&ready));
        Ok(Stamp::new(bytes, known.mode(), seen))
    }
}

impl Drop for Fresh {
    fn drop(&mut self) {
        remove(&self.path);
    }
}

pub(crate) fn remove(path: &Path) {
    let removed = fs::remove_file(path);
    if removed.is_err_and(|error| !is_missing(&error)) && system::forget_rules(path).is_ok() {
        fs::remove_file(path).ok();
    }
}

pub(super) fn is_possible(job: &Job<'_>) -> bool {
    job.before.known.nlink() == 1 && system::may_leave_its_folder(job.target)
}

pub(super) fn write(job: &Job<'_>, staged: Staged, kept: &Kept) -> Result<Way, Refused> {
    let old = Some(job.before.stamp.sum());
    let disk = &job.before.known;
    let writing = kept.exchanging(job.subject, staged, disk, old, &job.sum);
    let path = match (&writing, staged) {
        (Some(writing), _) => writing.fresh.clone(),
        (None, Staged::Beside) if !job.subject.is_private() => fresh_name(job.target),
        (None, _) => return Ok(Way::Blocked),
    };
    let fresh = match Fresh::create(path, ONLY_MINE) {
        Err(error) if is_full(&error) => return Err(error.into()),
        Err(_) => return Ok(Way::Blocked),
        Ok(fresh) => fresh,
    };
    (&fresh.file).write_all(job.bytes)?;
    if !dressed_alike(job, &fresh)? {
        return Ok(Way::Blocked);
    }
    flush::onto_the_disk(&fresh.file)?;
    let ready = Seen::of(&fresh.file.metadata()?);
    match system::exchange(&fresh.path, job.target) {
        Err(error) if is_missing(&error) => return Err(Refused::Gone),
        Err(_) => return Ok(Way::Blocked),
        Ok(()) => flush::folder_of(job.target),
    }
    let taken = match read(&fresh.path) {
        Ok(taken) => taken,
        Err(error) => {
            system::exchange(&fresh.path, job.target).ok();
            return Err(error.into());
        }
    };
    if !taken.stamp.same_text(&job.before.stamp) {
        put_back(job, &fresh, &taken, kept);
        return Err(Refused::Changed(Box::new(Found::Missing)));
    }
    let held = Taken::hold(&fresh.path, *taken.stamp.sum()).ok();
    kept.take(job.subject, &fresh.path, taken.stamp.sum());
    Ok(Way::Done(Saved {
        stamp: fresh.stamp(job.bytes, ready)?,
        taken: held,
    }))
}

fn put_back(job: &Job<'_>, fresh: &Fresh, taken: &Raw, kept: &Kept) {
    let mut there = job.sum;
    let mut here = *taken.stamp.sum();
    for _ in 0..MOST_EXCHANGES {
        if system::exchange(&fresh.path, job.target).is_err() {
            break;
        }
        let Ok(out) = read(&fresh.path) else {
            break;
        };
        let was_expected = *out.stamp.sum() == there;
        there = here;
        here = *out.stamp.sum();
        if was_expected {
            break;
        }
    }
    flush::folder_of(job.target);
    if here != job.sum {
        kept.take_aside(job.subject, &fresh.path, &here);
    }
}

pub(super) fn create(
    target: &Path,
    subject: Subject<'_>,
    bytes: &[u8],
    mode: Option<u32>,
    kept: &Kept,
) -> io::Result<Stamp> {
    let folder = fs::metadata(target.parent().unwrap_or(target))?;
    let new = sum(bytes);
    let writing = [Staged::Apart, Staged::Beside]
        .into_iter()
        .find_map(|staged| kept.exchanging(subject, staged, &folder, None, &new));
    let path = match &writing {
        Some(writing) => writing.fresh.clone(),
        None if subject.is_private() => return create_in_place(target, bytes, mode),
        None => fresh_name(target),
    };
    let fresh = Fresh::create(path, AS_USUAL)?;
    (&fresh.file).write_all(bytes)?;
    if let Some(mode) = mode {
        let rights = Permissions::from_mode(mode & RIGHTS);
        fresh.file.set_permissions(rights)?;
    }
    flush::onto_the_disk(&fresh.file)?;
    let ready = Seen::of(&fresh.file.metadata()?);
    match system::settle(&fresh.path, target) {
        Ok(()) => {
            flush::folder_of(target);
            fresh.stamp(bytes, ready)
        }
        Err(error) if is_taken(&error) => Err(error),
        Err(_) => create_in_place(target, bytes, mode),
    }
}

fn create_in_place(target: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<Stamp> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| flush::onto_the_disk(&file));
    if let Err(error) = written {
        fs::remove_file(target).ok();
        return Err(error);
    }
    if let Some(mode) = mode {
        file.set_permissions(Permissions::from_mode(mode & RIGHTS))
            .ok();
    }
    flush::folder_of(target);
    let known = file.metadata()?;
    Ok(Stamp::new(bytes, known.mode(), Some(Seen::of(&known))))
}

fn is_taken(error: &io::Error) -> bool {
    error.kind() == ErrorKind::AlreadyExists
}

fn dressed_alike(job: &Job<'_>, fresh: &Fresh) -> io::Result<bool> {
    let like = File::open(job.target)?;
    if system::dress(&like, &fresh.file).is_err() {
        return Ok(false);
    }
    let (wanted, worn) = (like.metadata()?, fresh.file.metadata()?);
    fresh.file.set_modified(SystemTime::now())?;
    if let Ok(born) = wanted.created() {
        system::born(&fresh.file, born).ok();
    }
    let look = |known: &Metadata| (known.mode(), known.uid(), known.gid());
    Ok(look(&wanted) == look(&worn) && second_fork(job.target) == second_fork(&fresh.path))
}

fn second_fork(path: &Path) -> u64 {
    fs::metadata(path.join(SECOND_FORK)).map_or(0, |fork| fork.len())
}

pub(crate) fn fresh_name(target: &Path) -> PathBuf {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let room = LONGEST_NAME - 1 - TAG.len() - DICE;
    let stem = &name[..name.floor_char_boundary(room)];
    let dice = format!("{:016x}", RandomState::new().build_hasher().finish());
    target.with_file_name(format!(".{stem}{TAG}{}", &dice[..DICE]))
}

pub(crate) fn is_a_fresh_name(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    name.and_then(|name| name.rsplit_once(TAG))
        .is_some_and(|(stem, dice)| {
            stem.starts_with('.')
                && dice.len() == DICE
                && dice.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

fn is_full(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_beside_a_file_is_hidden_fits_and_is_known_again() {
        for name in ["total.rs", "счёт.txt", ".env", &"ж".repeat(127)] {
            let path = fresh_name(&Path::new("/shop").join(name));
            let told = path.file_name().unwrap().to_str().unwrap();
            assert!(
                told.starts_with('.') && told.len() <= LONGEST_NAME,
                "{told}"
            );
            assert!(is_a_fresh_name(&path), "{told}");
        }
        for name in [
            "total.usta-1234abcd",
            ".total.usta-1234",
            ".total.rs",
            ".usta",
        ] {
            assert!(!is_a_fresh_name(&Path::new("/shop").join(name)), "{name}");
        }
    }
}
