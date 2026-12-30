mod android;
mod apple;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::detect::{Finding, parts};
use crate::suggest::quote;

pub use android::AndroidApp;
pub use apple::AppleApp;

const FLUTTER_RUN: &str = "flutter run";
const FLUTTER: &str = "Flutter";
const ANDROID: &str = "Android";
const XCODE: &str = "Xcode";
const DART_LIVES_IN: &str = "lib";
const MOST_FILES: usize = 5_000;
const DEVICE_FLAGS: [&str; 2] = ["-d", "--device-id"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunsOn {
    Android,
    Iphone,
    Simulator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim<'a> {
    pub on: RunsOn,
    pub serial: &'a str,
    pub adb: &'a str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Apps {
    pub flutter_in: Option<PathBuf>,
    pub android: Option<AndroidApp>,
    pub apple: Option<AppleApp>,
}

impl Apps {
    pub fn read(root: &Path) -> Self {
        let found = parts(root).unwrap_or_default();
        let of = |label: &str| {
            let is_it = |finding: &Finding| finding.label == label;
            let place = found.iter().find(|(_, finding)| is_it(finding));
            place.map(|(folder, _)| folder.as_path())
        };
        if let Some(folder) = of(FLUTTER) {
            return Self {
                flutter_in: folder.strip_prefix(root).ok().map(Path::to_path_buf),
                android: AndroidApp::read(root, &folder.join("android")),
                apple: AppleApp::read(root, &folder.join("ios")),
            };
        }
        Self {
            flutter_in: None,
            android: of(ANDROID).and_then(|folder| AndroidApp::read(root, folder)),
            apple: of(XCODE).and_then(|folder| AppleApp::read(root, folder)),
        }
    }

    pub fn is_flutter(&self) -> bool {
        self.flutter_in.is_some()
    }

    pub fn can_run_on(&self, on: RunsOn) -> bool {
        self.is_flutter()
            || match on {
                RunsOn::Android => self.android.is_some(),
                RunsOn::Iphone | RunsOn::Simulator => self.apple.is_some(),
            }
    }

    pub fn line(&self, dev: Option<&str>, aim: Aim<'_>) -> Option<String> {
        match dev {
            Some(dev) => aimed_flutter(dev, aim.serial),
            None if self.is_flutter() => None,
            None => match aim.on {
                RunsOn::Android => Some(self.android.as_ref()?.line(aim)),
                RunsOn::Iphone | RunsOn::Simulator => Some(self.apple.as_ref()?.line(aim)),
            },
        }
    }
}

pub fn is_flutter_run(command: &str) -> bool {
    end_of_flutter_run(command).is_some()
}

pub fn last_dart_change(folder: &Path) -> Option<SystemTime> {
    let mut left = vec![folder.join(DART_LIVES_IN)];
    let mut seen = 0;
    let mut last = None;
    while let Some(folder) = left.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            seen += 1;
            if seen > MOST_FILES {
                return last;
            }
            let path = entry.path();
            let kind = entry.file_type();
            if kind.is_ok_and(|kind| kind.is_dir()) {
                left.push(path);
            } else if path.extension().is_some_and(|kind| kind == "dart") {
                let changed = entry.metadata().and_then(|file| file.modified()).ok();
                last = last.max(changed);
            }
        }
    }
    last
}

fn end_of_flutter_run(command: &str) -> Option<usize> {
    let end = command.find(FLUTTER_RUN)? + FLUTTER_RUN.len();
    let goes_on = &command[end..];
    (goes_on.is_empty() || goes_on.starts_with([' ', ';', '&', '|'])).then_some(end)
}

fn aimed_flutter(command: &str, serial: &str) -> Option<String> {
    let end = end_of_flutter_run(command)?;
    let (runs, rest) = command.split_at(end);
    let serial = quote(serial);
    let mut words: Vec<&str> = Vec::new();
    let mut given = rest.split(' ').filter(|word| !word.is_empty());
    while let Some(word) = given.next() {
        let is_flag = DEVICE_FLAGS.contains(&word);
        let is_whole = DEVICE_FLAGS.iter().any(|flag| {
            let value = word.strip_prefix(flag);
            value.is_some_and(|value| value.starts_with('='))
        });
        if is_flag {
            given.next();
        } else if !is_whole {
            words.push(word);
        }
    }
    let rest: String = words.iter().map(|word| format!(" {word}")).collect();
    Some(format!("{runs} -d {serial}{rest}"))
}

fn within(root: &Path, folder: &Path, line: String) -> String {
    let inside = folder.strip_prefix(root).unwrap_or(folder);
    let inside = inside.to_string_lossy();
    if inside.is_empty() {
        line
    } else {
        format!("cd {} && {line}", quote(&inside))
    }
}

fn is_plain(id: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '-');
    !id.is_empty() && id.chars().all(plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flutter_command_gets_the_device_and_keeps_the_rest() {
        for (written, aimed) in [
            ("flutter run", "flutter run -d R58N12ABCDE"),
            (
                "cd app && fvm flutter run --flavor dev",
                "cd app && fvm flutter run -d R58N12ABCDE --flavor dev",
            ),
            (
                "flutter run -d chrome --web-port 80",
                "flutter run -d R58N12ABCDE --web-port 80",
            ),
            (
                "flutter run --device-id=macos",
                "flutter run -d R58N12ABCDE",
            ),
        ] {
            let line = aimed_flutter(written, "R58N12ABCDE");
            assert_eq!(line.as_deref(), Some(aimed), "{written}");
        }
        assert_eq!(aimed_flutter("npm run dev", "R58N12ABCDE"), None);
        assert_eq!(aimed_flutter("flutter runner", "R58N12ABCDE"), None);
        assert_eq!(
            aimed_flutter("flutter run", "192.168.1.20:5555").as_deref(),
            Some("flutter run -d '192.168.1.20:5555'")
        );
    }
}
