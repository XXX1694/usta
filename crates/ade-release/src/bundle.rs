use std::fs;
use std::path::{Path, PathBuf};

use crate::fault::Fault;
use crate::version::Release;

pub const IDENTITY: &str = "dev.usta.app";
const INFO: &str = "Contents/Info.plist";
const PROGRAM: &str = "Contents/MacOS/Usta";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub release: Release,
    pub least_macos: Option<String>,
}

pub fn plist_value(text: &str, key: &str) -> Option<String> {
    let (_, after) = text.split_once(&format!("<key>{key}</key>"))?;
    let (_, after) = after.split_once("<string>")?;
    let (value, _) = after.split_once("</string>")?;
    Some(value.trim().to_owned()).filter(|value| !value.is_empty())
}

impl Info {
    pub fn of(bundle: &Path) -> Result<Self, Fault> {
        let text = fs::read_to_string(bundle.join(INFO)).map_err(|_| Fault::AnotherVersion)?;
        Self::read(&text).ok_or(Fault::AnotherVersion)
    }

    fn read(text: &str) -> Option<Self> {
        let is_usta = plist_value(text, "CFBundleIdentifier").is_some_and(|it| it == IDENTITY);
        let version = plist_value(text, "CFBundleShortVersionString").filter(|_| is_usta)?;
        let build = plist_value(text, "CFBundleVersion");
        Some(Self {
            release: Release::installed(&version, build.as_deref())?,
            least_macos: plist_value(text, "LSMinimumSystemVersion"),
        })
    }
}

pub(crate) fn program_in(bundle: &Path) -> PathBuf {
    bundle.join(PROGRAM)
}

pub(crate) fn is_a_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|known| known.is_dir())
}

pub(crate) fn weight(folder: &Path) -> u64 {
    let Ok(inside) = fs::read_dir(folder) else {
        return 0;
    };
    let weights = inside.flatten().map(|entry| match entry.metadata() {
        Ok(known) if known.is_dir() => weight(&entry.path()),
        Ok(known) => known.len(),
        Err(_) => 0,
    });
    weights.sum()
}
