use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

const OWN: &str = "usta";
const LOCK: &str = "usta/checkpoints.lock";
const HELD_BY_GIT: &str = "index.lock";
const LONGEST_AT_THE_LOCK: Duration = Duration::from_secs(3);
const ASKS_AGAIN: Duration = Duration::from_millis(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlierStates {
    None,
    CanGo,
    Stay,
}

#[derive(Debug, thiserror::Error)]
pub enum StatesStay {
    #[error("git is at work there")]
    GitAtWork,
    #[error("a point to go back to is being kept there")]
    Held,
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub(super) fn alone_in(git_dir: &Path) -> io::Result<File> {
    waits_alone(git_dir, File::lock)
}

fn waits_alone(git_dir: &Path, waits: impl Fn(&File) -> io::Result<()>) -> io::Result<File> {
    let place = git_dir.join(LOCK);
    loop {
        fs::create_dir_all(git_dir.join(OWN))?;
        let alone = File::create(&place)?;
        waits(&alone)?;
        if is_the_file_at(&alone, &place) {
            return Ok(alone);
        }
    }
}

fn is_the_file_at(held: &File, place: &Path) -> bool {
    let (Ok(held), Ok(there)) = (held.metadata(), fs::symlink_metadata(place)) else {
        return false;
    };
    (held.dev(), held.ino()) == (there.dev(), there.ino())
}

fn is_a_folder_of_its_own(own: &Path) -> bool {
    fs::symlink_metadata(own).is_ok_and(|found| found.is_dir())
}

fn git_is_at_work(git_dir: &Path) -> bool {
    fs::symlink_metadata(git_dir.join(HELD_BY_GIT)).is_ok()
}

fn is_free(alone: &File) -> Result<(), StatesStay> {
    match alone.try_lock() {
        Ok(()) => Ok(()),
        Err(TryLockError::WouldBlock) => Err(StatesStay::Held),
        Err(TryLockError::Error(error)) => Err(error.into()),
    }
}

pub fn earlier_states(git_dir: &Path) -> EarlierStates {
    if !is_a_folder_of_its_own(&git_dir.join(OWN)) {
        return EarlierStates::None;
    }
    match git_is_at_work(git_dir) {
        true => EarlierStates::Stay,
        false => EarlierStates::CanGo,
    }
}

pub fn forgets_earlier_states(git_dir: &Path) -> Result<(), StatesStay> {
    let until = Instant::now() + LONGEST_AT_THE_LOCK;
    forgets_once_free(git_dir, || {
        let goes_on = Instant::now() < until;
        if goes_on {
            thread::sleep(ASKS_AGAIN);
        }
        goes_on
    })
}

fn forgets_once_free(git_dir: &Path, mut waits: impl FnMut() -> bool) -> Result<(), StatesStay> {
    let own = git_dir.join(OWN);
    if !is_a_folder_of_its_own(&own) {
        return Ok(());
    }
    let place = git_dir.join(LOCK);
    let mut kept = OpenOptions::new();
    let alone = kept.write(true).create(true).truncate(false).open(&place)?;
    while let Err(held) = is_free(&alone) {
        if !matches!(held, StatesStay::Held) || !waits() {
            return Err(held);
        }
    }
    if !is_the_file_at(&alone, &place) || !is_a_folder_of_its_own(&own) {
        return Err(StatesStay::Held);
    }
    if git_is_at_work(git_dir) {
        return Err(StatesStay::GitAtWork);
    }
    fs::remove_dir_all(&own)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::fs::{self, File};

    use super::{
        EarlierStates, LOCK, StatesStay, alone_in, earlier_states, forgets_earlier_states,
        forgets_once_free, is_the_file_at, waits_alone,
    };

    fn kept_in(git_dir: &std::path::Path) {
        fs::create_dir_all(git_dir.join("usta/checkpoints/objects")).unwrap();
        fs::create_dir_all(git_dir.join("usta/reverted")).unwrap();
        fs::write(git_dir.join("usta/reverted/one.patch"), "theirs\n").unwrap();
    }

    #[test]
    fn who_waited_while_the_folder_was_taken_away_holds_the_file_that_stands_there() {
        let room = tempfile::tempdir().unwrap();
        let git_dir = room.path();
        let place = git_dir.join(LOCK);
        let waited = Cell::new(0);
        let meanwhile_taken = |alone: &File| {
            waited.set(waited.get() + 1);
            if waited.get() == 1 {
                fs::remove_dir_all(git_dir.join("usta"))?;
            }
            alone.lock()
        };

        let alone = waits_alone(git_dir, meanwhile_taken).unwrap();

        assert_eq!(waited.get(), 2, "it asked again");
        assert!(is_the_file_at(&alone, &place));
        let other = File::open(&place).unwrap();
        assert!(other.try_lock().is_err(), "nobody else comes in beside it");
    }

    #[test]
    fn the_folder_goes_whole_when_nobody_is_at_work_there() {
        let room = tempfile::tempdir().unwrap();
        kept_in(room.path());
        assert_eq!(earlier_states(room.path()), EarlierStates::CanGo);
        assert!(!room.path().join(LOCK).exists(), "a look writes nothing");

        forgets_earlier_states(room.path()).unwrap();

        assert!(!room.path().join("usta").exists());
        assert_eq!(earlier_states(room.path()), EarlierStates::None);
        forgets_earlier_states(room.path()).unwrap();
    }

    #[test]
    fn it_stays_while_a_point_is_being_kept_and_nobody_waits_longer() {
        let room = tempfile::tempdir().unwrap();
        kept_in(room.path());
        let keeper = alone_in(room.path()).unwrap();
        let asked = Cell::new(0);
        let twice = || {
            asked.set(asked.get() + 1);
            asked.get() < 2
        };

        let refused = forgets_once_free(room.path(), twice);

        assert!(matches!(refused, Err(StatesStay::Held)), "{refused:?}");
        assert_eq!(asked.get(), 2, "it asked again before it gave up");
        assert!(room.path().join("usta/reverted/one.patch").is_file());
        drop(keeper);
    }

    #[test]
    fn a_point_that_is_kept_just_then_is_waited_for() {
        let room = tempfile::tempdir().unwrap();
        kept_in(room.path());
        let keeper = RefCell::new(Some(alone_in(room.path()).unwrap()));
        let until_it_is_free = || {
            drop(keeper.borrow_mut().take());
            true
        };

        forgets_once_free(room.path(), until_it_is_free).unwrap();

        assert!(keeper.borrow().is_none(), "the keeper had to let go first");
        assert!(!room.path().join("usta").exists());
    }

    #[test]
    fn it_stays_while_git_holds_the_index() {
        let room = tempfile::tempdir().unwrap();
        kept_in(room.path());
        fs::write(room.path().join("usta/back.mark"), "held by Usta\n").unwrap();
        fs::hard_link(
            room.path().join("usta/back.mark"),
            room.path().join("index.lock"),
        )
        .unwrap();

        assert_eq!(earlier_states(room.path()), EarlierStates::Stay);
        let refused = forgets_earlier_states(room.path());
        assert!(matches!(refused, Err(StatesStay::GitAtWork)), "{refused:?}");
        assert!(room.path().join("usta/back.mark").is_file());
    }

    #[test]
    fn a_link_in_the_place_of_the_folder_is_not_followed() {
        let room = tempfile::tempdir().unwrap();
        let elsewhere = room.path().join("elsewhere");
        let git_dir = room.path().join("git");
        fs::create_dir_all(&git_dir).unwrap();
        kept_in(&elsewhere);
        std::os::unix::fs::symlink(elsewhere.join("usta"), git_dir.join("usta")).unwrap();

        assert_eq!(earlier_states(&git_dir), EarlierStates::None);
        forgets_earlier_states(&git_dir).unwrap();

        assert!(elsewhere.join("usta/reverted/one.patch").is_file());
        assert!(git_dir.join("usta").is_symlink());
    }
}
