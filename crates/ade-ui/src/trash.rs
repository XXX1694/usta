use std::io;
use std::path::{Path, PathBuf};

use gpui_kit::{App, Global};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Trash {
    #[default]
    OfMacos,
    Folder(PathBuf),
}

impl Global for Trash {}

impl Trash {
    pub fn of(cx: &App) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_default()
    }

    pub fn take(&self, file: &Path) -> io::Result<()> {
        match self {
            Trash::OfMacos => take(file),
            Trash::Folder(folder) => {
                let name = file.file_name().unwrap_or_default();
                std::fs::rename(file, folder.join(name))
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn take(file: &Path) -> io::Result<()> {
    use objc2_foundation::{NSFileManager, NSString, NSURL};

    let path = NSString::from_str(&file.to_string_lossy());
    let place = NSURL::fileURLWithPath(&path);
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&place, None)
        .map_err(|error| io::Error::other(error.localizedDescription().to_string()))
}

#[cfg(not(target_os = "macos"))]
fn take(_: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
