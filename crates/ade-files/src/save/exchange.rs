use std::fs::{self, File, Metadata, OpenOptions, Permissions};
use std::hash::{BuildHasher as _, Hasher as _, RandomState};
use std::io::{self, ErrorKind, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::{Job, Refused, Staged, Way, system};
use crate::kept::Kept;
use crate::open::{Found, Raw, is_missing, read};
use crate::stamp::{Seen, Stamp};

const TAG: &str = ".usta-";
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
    let writing = kept.exchanging(job.target, staged, job.before, &job.sum);
    let path = match (&writing, staged) {
        (Some(writing), _) => writing.fresh.clone(),
        (None, Staged::Beside) => fresh_name(job.target),
        (None, Staged::Apart) => return Ok(Way::Blocked),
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
    onto_the_disk(&fresh.file)?;
    let ready = Seen::of(&fresh.file.metadata()?);
    match system::exchange(&fresh.path, job.target) {
        Err(error) if is_missing(&error) => return Err(Refused::Gone),
        Err(_) => return Ok(Way::Blocked),
        Ok(()) => sync_folder(job.target),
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
    kept.take(job.target, &fresh.path);
    Ok(Way::Done(fresh.stamp(job.bytes, ready)?))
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
    sync_folder(job.target);
    if here != job.sum {
        kept.take_aside(job.target, &fresh.path);
    }
}

pub(super) fn create(target: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<Stamp> {
    let fresh = Fresh::create(fresh_name(target), AS_USUAL)?;
    (&fresh.file).write_all(bytes)?;
    if let Some(mode) = mode {
        let rights = Permissions::from_mode(mode & RIGHTS);
        fresh.file.set_permissions(rights)?;
    }
    onto_the_disk(&fresh.file)?;
    let ready = Seen::of(&fresh.file.metadata()?);
    match system::settle(&fresh.path, target) {
        Err(error) if error.kind() == ErrorKind::Unsupported => {
            let mut whole = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(target)?;
            whole.write_all(bytes)?;
            onto_the_disk(&whole)?;
        }
        settled => settled?,
    }
    sync_folder(target);
    fresh.stamp(bytes, ready)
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
    Ok(look(&wanted) == look(&worn))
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

pub(crate) fn onto_the_disk(file: &File) -> io::Result<()> {
    match file.sync_all() {
        Err(error) if is_not_for_this_disk(&error) => {
            use std::os::fd::AsRawFd as _;

            match unsafe { libc::fsync(file.as_raw_fd()) } {
                0 => Ok(()),
                _ => Err(io::Error::last_os_error()),
            }
        }
        synced => synced,
    }
}

fn is_not_for_this_disk(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::ENOTSUP | libc::ENOTTY | libc::EINVAL)
    )
}

fn sync_folder(target: &Path) {
    if let Some(folder) = target.parent().and_then(|folder| File::open(folder).ok()) {
        onto_the_disk(&folder).ok();
    }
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
