use std::path::Path;
use std::time::Duration;

use super::link::Link;
use super::{QUICK, SLOW, fence, input};
use crate::error::DeviceError;
use crate::logbook::{Book, Entry};

const INSTALLS_WITHIN: Duration = Duration::from_secs(240);
const MOST_LINES: &str = "3000";
const DONE: &str = "Success";

#[derive(Clone, Debug)]
pub(crate) struct AndroidByCable {
    link: Link,
}

fn is_done(said: &str, what: &str) -> Result<(), DeviceError> {
    if said.lines().any(|line| line.trim() == DONE) {
        return Ok(());
    }
    Err(DeviceError::Failed {
        program: what.to_owned(),
        detail: said.trim().to_owned(),
    })
}

fn named(app: &str) -> Result<&str, DeviceError> {
    let not_one = || DeviceError::Refused(format!("{app} is not the package of an app"));
    input::package_in(app).ok_or_else(not_one)
}

impl AndroidByCable {
    pub(super) fn over(link: Link) -> Self {
        Self { link }
    }

    fn is_ours<'a>(&self, app: &'a str) -> Result<&'a str, DeviceError> {
        let app = named(app)?;
        fence::is_for_developers(&self.link, app)?;
        Ok(app)
    }

    pub(crate) fn installs(&self, build: &Path) -> Result<(), DeviceError> {
        let build = build.to_string_lossy();
        let said = self
            .link
            .text(&["install", "-r", &build], INSTALLS_WITHIN)?;
        is_done(&said, "adb install")
    }

    pub(crate) fn removes(&self, app: &str) -> Result<(), DeviceError> {
        let app = self.is_ours(app)?;
        let said = self.link.text(&["uninstall", app], SLOW)?;
        is_done(&said, "adb uninstall")
    }

    pub(crate) fn clears(&self, app: &str) -> Result<(), DeviceError> {
        let app = self.is_ours(app)?;
        let said = self.link.shell(&["pm", "clear", app], SLOW)?;
        is_done(&said, "pm clear")
    }

    pub(crate) fn log(&self, app: &str) -> Result<Vec<Entry>, DeviceError> {
        let app = self.is_ours(app)?;
        let running = match self.link.shell(&["pidof", "-s", app], QUICK) {
            Ok(said) => Some(said.trim().to_owned()),
            Err(silent) if silent.failed_silently() => None,
            Err(other) => return Err(other),
        };
        let is_a_number =
            |pid: &String| !pid.is_empty() && pid.bytes().all(|it| it.is_ascii_digit());
        let mut book = Book::default();
        let crashes = ["logcat", "-b", "crash", "-v", "time", "-d"];
        book.adds_a_crash(&self.link.text(&crashes, QUICK)?, app);
        if let Some(pid) = running.filter(is_a_number) {
            let of = format!("--pid={pid}");
            let words = ["logcat", "-d", "-v", "time", "-t", MOST_LINES, &of];
            let told = self.link.text(&words, SLOW)?;
            told.lines().for_each(|line| book.logcat(line));
        }
        Ok(book.entries())
    }
}
