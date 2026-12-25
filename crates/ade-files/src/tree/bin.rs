use std::path::{Path, PathBuf};

use super::acts::{NotMade, rename};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binned {
    pub was: PathBuf,
    now: PathBuf,
}

#[cfg(target_os = "macos")]
fn moved(path: &Path) -> Result<PathBuf, NotMade> {
    use std::io;

    use objc2_foundation::{NSFileManager, NSString, NSURL};

    let spelled = path.to_str().ok_or(io::ErrorKind::InvalidFilename);
    let spelled = spelled.map_err(io::Error::from)?;
    path.symlink_metadata()?;
    let file = NSURL::fileURLWithPath(&NSString::from_str(spelled));
    let mut there = None;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&file, Some(&mut there))
        .map_err(|error| {
            NotMade::Failed(io::Error::other(error.localizedDescription().to_string()))
        })?;
    let there = there.and_then(|there| there.path());
    let there = there.ok_or_else(|| NotMade::Failed(io::ErrorKind::NotFound.into()))?;
    Ok(PathBuf::from(there.to_string()))
}

#[cfg(not(target_os = "macos"))]
fn moved(_: &Path) -> Result<PathBuf, NotMade> {
    Err(NotMade::Failed(std::io::ErrorKind::Unsupported.into()))
}

pub fn into_the_bin(path: &Path) -> Result<Binned, NotMade> {
    Ok(Binned {
        now: moved(path)?,
        was: path.to_owned(),
    })
}

pub fn out_of_the_bin(binned: &Binned) -> Result<(), NotMade> {
    rename(&binned.now, &binned.was)
}
