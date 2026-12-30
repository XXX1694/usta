use std::path::Path;
use std::time::Duration;

use ade_core::Program;

use crate::error::DeviceError;

const QUICK: Duration = Duration::from_secs(40);
const INSTALLS_WITHIN: Duration = Duration::from_secs(240);
const LONGEST: usize = 155;
const OF_AN_APP: &str = "appDataContainer";

#[derive(Clone, Debug)]
pub(crate) struct IphoneByCable {
    xcrun: Program,
    udid: String,
}

fn is_plain(id: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '.' | '_');
    !id.is_empty() && !id.starts_with('-') && id.len() <= LONGEST && id.chars().all(plain)
}

fn checked(id: &str) -> Result<&str, DeviceError> {
    let refused = || DeviceError::Refused(format!("{id} is not the name of an app or a phone"));
    is_plain(id).then_some(id).ok_or_else(refused)
}

impl IphoneByCable {
    pub(crate) fn of(xcrun: &Program, udid: &str) -> Result<Self, DeviceError> {
        Ok(Self {
            xcrun: xcrun.clone(),
            udid: checked(udid)?.to_owned(),
        })
    }

    fn does(&self, deed: &[&str], rest: &[&str], patience: Duration) -> Result<(), DeviceError> {
        let mut words = vec!["devicectl", "device"];
        words.extend(deed);
        words.extend(["--device", &self.udid]);
        words.extend(rest);
        self.xcrun.text(&words, patience)?;
        Ok(())
    }

    pub(crate) fn installs(&self, build: &Path) -> Result<(), DeviceError> {
        let build = build.to_string_lossy();
        self.does(&["install", "app"], &[&build], INSTALLS_WITHIN)
    }

    pub(crate) fn opens(&self, app: &str, link: &str) -> Result<(), DeviceError> {
        let opens = ["--payload-url", link, checked(app)?];
        self.does(&["process", "launch"], &opens, QUICK)
    }

    pub(crate) fn gets(&self, app: &str, inside: &str, to: &Path) -> Result<(), DeviceError> {
        let to = to.to_string_lossy();
        let words = ["--source", inside, "--destination", &to];
        self.copies("from", app, &words)
    }

    pub(crate) fn puts(&self, app: &str, file: &Path, inside: &str) -> Result<(), DeviceError> {
        let file = file.to_string_lossy();
        let words = ["--source", &file, "--destination", inside];
        self.copies("to", app, &words)
    }

    fn copies(&self, way: &str, app: &str, places: &[&str]) -> Result<(), DeviceError> {
        let mut words = vec!["--domain-type", OF_AN_APP, "--domain-identifier"];
        words.push(checked(app)?);
        words.extend(places);
        self.does(&["copy", way], &words, QUICK)
    }

    pub(crate) fn removes(&self, app: &str) -> Result<(), DeviceError> {
        self.does(&["uninstall", "app"], &[checked(app)?], QUICK)
    }
}
