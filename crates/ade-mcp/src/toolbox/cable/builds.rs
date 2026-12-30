use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ade_devices::app_in;
use ade_devices::phones::Make;
use ade_project::Apps;

const APKS: [&str; 5] = [
    "build/app/outputs/flutter-apk/app-debug.apk",
    "app/build/outputs/apk/debug/app-debug.apk",
    "android/app/build/outputs/apk/debug/app-debug.apk",
    "build/app/outputs/apk/debug/app-debug.apk",
    "build/outputs/apk/debug/app-debug.apk",
];
const APPS: [&str; 3] = [
    "build/ios/iphoneos",
    "build/Build/Products/Debug-iphoneos",
    "ios/build/Build/Products/Debug-iphoneos",
];
const NAMELESS: &str = "Careful: Usta could not read from this file which app it is.";
const NOT_COMPARED: &str = "Careful: Usta could not read from this project which app is its own.";
const BESIDE: usize = 2;
const MOST_FILES: usize = 50_000;
const MEGABYTE: u64 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Build {
    pub(super) file: PathBuf,
    changed: Option<SystemTime>,
    size: u64,
    files: usize,
    app: Option<String>,
}

#[derive(Default)]
struct Weight {
    changed: Option<SystemTime>,
    size: u64,
    files: usize,
}

impl Weight {
    fn of(file: &Path) -> Option<Self> {
        let mut weight = Self::default();
        let mut waits = vec![file.to_owned()];
        while let Some(path) = waits.pop() {
            let known = fs::symlink_metadata(&path).ok()?;
            weight.changed = weight.changed.max(known.modified().ok());
            weight.files += 1;
            if weight.files > MOST_FILES {
                return None;
            }
            if known.is_dir() {
                let inside = fs::read_dir(&path).ok()?.flatten();
                waits.extend(inside.map(|entry| entry.path()));
            } else {
                weight.size += known.len();
            }
        }
        Some(weight)
    }
}

fn ending(make: Make) -> &'static str {
    match make {
        Make::Android => "apk",
        Make::Iphone => "app",
    }
}

impl Build {
    fn of(file: PathBuf) -> Option<Self> {
        let Weight {
            changed,
            size,
            files,
        } = Weight::of(&file)?;
        Some(Self {
            file,
            changed,
            size,
            files,
            app: None,
        })
    }

    pub(super) fn reading_its_app(self) -> Self {
        let app = app_in(&self.file);
        Self { app, ..self }
    }

    pub(super) fn installs(&self, shown: &str, own: &str) -> String {
        match (self.app.as_deref(), own) {
            (None, _) => format!("Installs {shown}\n{NAMELESS}"),
            (Some(app), "") => format!("Installs {app}\n{shown}\n{NOT_COMPARED}"),
            (Some(app), own) if app == own => format!("Installs {app}\n{shown}"),
            (Some(app), own) => format!(
                "Installs {app}\n{shown}\nCareful: the app of this project is {own}, not {app}."
            ),
        }
    }

    pub(super) fn named(folder: &Path, file: &str, make: Make) -> Result<Self, String> {
        let whole = within(folder, file)?;
        let has_its_ending = whole.extension().is_some_and(|it| it == ending(make));
        if !has_its_ending {
            return Err(format!("{file} is no .{} for this phone.", ending(make)));
        }
        Self::of(whole).ok_or_else(|| format!("There is no {file}."))
    }

    pub(super) fn any_file(folder: &Path, file: &str) -> Result<Self, String> {
        let found = Self::of(within(folder, file)?).filter(|found| found.file.is_file());
        found.ok_or_else(|| format!("{file} is not a file."))
    }

    pub(super) fn usual(folder: &Path, apps: &Apps, make: Make) -> Result<Self, String> {
        let places = [Some(folder.to_owned()), of_flutter(folder, apps)];
        let places = places.into_iter().flatten().take(BESIDE);
        let found = places.flat_map(|place| match make {
            Make::Android => APKS.map(|file| place.join(file)).to_vec(),
            Make::Iphone => APPS
                .iter()
                .flat_map(|at| apps_in(&place.join(at)))
                .collect(),
        });
        let builds = found.filter_map(|file| fs::canonicalize(file).ok());
        let root = fs::canonicalize(folder).unwrap_or_else(|_| folder.to_owned());
        let builds = builds.filter(|file| file.starts_with(&root));
        let newest = builds
            .filter_map(Self::of)
            .max_by_key(|build| build.changed);
        newest.ok_or_else(|| {
            format!(
                "There is no debug build of this project yet. Build it first, or pass file with \
                 the .{}.",
                ending(make)
            )
        })
    }

    pub(super) fn told(&self, folder: &Path) -> String {
        let root = fs::canonicalize(folder).unwrap_or_else(|_| folder.to_owned());
        let shown = self.file.strip_prefix(root).unwrap_or(&self.file);
        let shown = shown.display();
        match self.size / MEGABYTE {
            0 => shown.to_string(),
            size => format!("{shown}, {size} MB"),
        }
    }
}

fn of_flutter(folder: &Path, apps: &Apps) -> Option<PathBuf> {
    apps.flutter_in.as_ref().map(|inside| folder.join(inside))
}

fn apps_in(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let paths = entries.map(|entry| entry.path());
    paths
        .filter(|path| path.extension().is_some_and(|it| it == "app"))
        .collect()
}

fn within(folder: &Path, file: &str) -> Result<PathBuf, String> {
    let outside = || format!("{file} is not inside this project.");
    let root = fs::canonicalize(folder).map_err(|_| outside())?;
    let whole = fs::canonicalize(root.join(file)).map_err(|_| format!("There is no {file}."))?;
    match whole.starts_with(&root) {
        true => Ok(whole),
        false => Err(outside()),
    }
}
