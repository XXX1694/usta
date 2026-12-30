use std::fs;
use std::path::Path;
use std::time::Duration;

use ade_core::Program;
use serde::Deserialize;

use crate::error::DeviceError;

const QUICK: Duration = Duration::from_secs(40);
const INSTALLS_WITHIN: Duration = Duration::from_secs(240);
const LONGEST: usize = 155;
const LISTED: &str = "apps.json";
const OF_AN_APP: &str = "appDataContainer";

#[derive(Clone, Debug)]
pub(crate) struct IphoneByCable {
    xcrun: Program,
    udid: String,
}

#[derive(Deserialize)]
struct Answer {
    result: Found,
}

#[derive(Deserialize)]
struct Found {
    #[serde(default)]
    apps: Vec<App>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct App {
    bundle_identifier: String,
    built_by_developer: bool,
}

fn is_for_developers(json: &str, app: &str) -> Result<(), DeviceError> {
    let answer: Answer = serde_json::from_str(json).map_err(|error| {
        DeviceError::Parse(format!(
            "the list of apps is not what devicectl writes: {error}"
        ))
    })?;
    let mut apps = answer.result.apps.into_iter();
    match apps.any(|known| known.bundle_identifier == app && known.built_by_developer) {
        true => Ok(()),
        false => Err(DeviceError::Refused(format!(
            "{app} is not on this phone as an app a developer put there. This is the phone of a \
             person: only the app of this project may be used on it, and device_run or \
             device_install puts it there."
        ))),
    }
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

    fn is_ours<'a>(&self, app: &'a str) -> Result<&'a str, DeviceError> {
        let app = checked(app)?;
        let folder = tempfile::tempdir()?;
        let file = folder.path().join(LISTED);
        let answer = file.to_string_lossy();
        let words = ["--bundle-id", app, "-q", "--json-output", &answer];
        self.does(&["info", "apps"], &words, QUICK)?;
        is_for_developers(&fs::read_to_string(&file)?, app)?;
        Ok(app)
    }

    pub(crate) fn installs(&self, build: &Path) -> Result<(), DeviceError> {
        let build = build.to_string_lossy();
        self.does(&["install", "app"], &[&build], INSTALLS_WITHIN)
    }

    pub(crate) fn opens(&self, app: &str, link: &str) -> Result<(), DeviceError> {
        let opens = ["--payload-url", link, self.is_ours(app)?];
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
        words.push(self.is_ours(app)?);
        words.extend(places);
        self.does(&["copy", way], &words, QUICK)
    }

    pub(crate) fn removes(&self, app: &str) -> Result<(), DeviceError> {
        self.does(&["uninstall", "app"], &[self.is_ours(app)?], QUICK)
    }
}
