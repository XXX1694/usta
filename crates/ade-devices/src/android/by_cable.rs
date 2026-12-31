use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use std::{fs, process};

use super::link::Link;
use super::{QUICK, SLOW, fence, input};
use crate::error::DeviceError;
use crate::logbook::{Book, Entry};

const INSTALLS_WITHIN: Duration = Duration::from_secs(240);
const MOST_LINES: &str = "3000";
const DONE: &str = "Success";
const ON_THE_WAY: &str = "/data/local/tmp/usta-file";
const FILMED: &str = "/data/local/tmp/usta-film.mp4";
const SLACK: Duration = Duration::from_secs(20);
const VIEW: &str = "android.intent.action.VIEW";

static BROUGHT: AtomicU64 = AtomicU64::new(0);

fn a_place_on_the_way() -> String {
    let no = BROUGHT.fetch_add(1, Ordering::Relaxed);
    format!("{ON_THE_WAY}-{}-{no}", process::id())
}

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

    pub(crate) fn permits(&self, app: &str, what: &str, may: bool) -> Result<(), DeviceError> {
        let app = self.is_ours(app)?;
        let deed = if may { "grant" } else { "revoke" };
        let said = self.link.shell(&["pm", deed, app, what], QUICK)?;
        match said.trim() {
            "" => Ok(()),
            other => Err(DeviceError::Failed {
                program: format!("pm {deed}"),
                detail: other.to_owned(),
            }),
        }
    }

    pub(crate) fn opens(&self, app: &str, link: &str) -> Result<(), DeviceError> {
        let app = self.is_ours(app)?;
        let link = input::quoted(link);
        let words = ["am", "start", "-a", VIEW, "-d", &link, "-p", app];
        let said = self.link.shell(&words, SLOW)?;
        match input::complaint(&said) {
            Some(detail) => Err(DeviceError::Failed {
                program: "am start".to_owned(),
                detail,
            }),
            None => Ok(()),
        }
    }

    pub(crate) fn gets(&self, app: &str, inside: &str, to: &Path) -> Result<(), DeviceError> {
        let app = self.is_ours(app)?;
        let inside = input::quoted(inside);
        self.link
            .shell(&["run-as", app, "ls", "-ld", &inside], QUICK)?;
        let bytes = self
            .link
            .bytes(&["exec-out", "run-as", app, "cat", &inside], SLOW)?;
        fs::write(to, bytes)?;
        Ok(())
    }

    pub(crate) fn puts(&self, app: &str, file: &Path, inside: &str) -> Result<(), DeviceError> {
        let app = self.is_ours(app)?;
        let (file, inside) = (file.to_string_lossy(), input::quoted(inside));
        let on_the_way = a_place_on_the_way();
        self.link.text(&["push", &file, &on_the_way], SLOW)?;
        let copies = ["run-as", app, "cp", &on_the_way, &inside];
        let copied = self.link.shell(&copies, SLOW);
        let tidied = self.link.shell(&["rm", "-f", &on_the_way], QUICK);
        copied.and(tidied).map(drop)
    }

    pub(crate) fn films(&self, seconds: u64, to: &Path) -> Result<(), DeviceError> {
        let (limit, to) = (seconds.to_string(), to.to_string_lossy());
        let patience = Duration::from_secs(seconds) + SLACK;
        let words = ["screenrecord", "--time-limit", &limit, FILMED];
        let filmed = self.link.shell(&words, patience);
        let brought = filmed.and_then(|_| self.link.text(&["pull", FILMED, &to], SLOW));
        let tidied = self.link.shell(&["rm", "-f", FILMED], QUICK);
        brought.and(tidied).map(drop)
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
