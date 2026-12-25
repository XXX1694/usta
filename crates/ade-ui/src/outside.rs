use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::Program;
use ade_words as say;
use gpui_kit::{App, AppContext as _, Global, Window};

use crate::toasts::{self, Toast};

const PATIENCE: Duration = Duration::from_secs(15);
const OPENER: &str = "/usr/bin/open";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Manner {
    Goto(&'static str),
    Colons(&'static str),
    Line(&'static str),
    Asked,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Known {
    pub name: &'static str,
    id: &'static str,
    manner: Manner,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outside {
    pub known: &'static Known,
    pub app: PathBuf,
}

#[derive(Clone, Default)]
struct Outsiders(Arc<Vec<Outside>>);

impl Global for Outsiders {}

const fn known(name: &'static str, id: &'static str, manner: Manner) -> Known {
    Known { name, id, manner }
}

static KNOWN: [Known; 11] = [
    known(
        "VS Code",
        "com.microsoft.VSCode",
        Manner::Goto("Contents/Resources/app/bin/code"),
    ),
    known(
        "Cursor",
        "com.todesktop.230313mzl4w4u92",
        Manner::Goto("Contents/Resources/app/bin/cursor"),
    ),
    known(
        "Windsurf",
        "com.exafunction.windsurf",
        Manner::Goto("Contents/Resources/app/bin/windsurf"),
    ),
    known("Zed", "dev.zed.Zed", Manner::Colons("Contents/MacOS/cli")),
    known(
        "Sublime Text",
        "com.sublimetext.4",
        Manner::Colons("Contents/SharedSupport/bin/subl"),
    ),
    known(
        "Xcode",
        "com.apple.dt.Xcode",
        Manner::Line("Contents/Developer/usr/bin/xed"),
    ),
    known("Android Studio", "com.google.android.studio", Manner::Asked),
    known("IntelliJ IDEA", "com.jetbrains.intellij", Manner::Asked),
    known("WebStorm", "com.jetbrains.WebStorm", Manner::Asked),
    known("PyCharm", "com.jetbrains.pycharm", Manner::Asked),
    known("RustRover", "com.jetbrains.rustrover", Manner::Asked),
];

impl Known {
    fn tool(&self, app: &Path) -> PathBuf {
        match self.manner {
            Manner::Goto(tool) | Manner::Colons(tool) | Manner::Line(tool) => app.join(tool),
            Manner::Asked => OPENER.into(),
        }
    }

    fn words(&self, app: &Path, path: &Path, place: Option<(usize, usize)>) -> Vec<OsString> {
        let whole = path.as_os_str().to_owned();
        let is_asked = self.manner == Manner::Asked;
        let Some((line, column)) = place else {
            return match is_asked {
                true => vec!["-a".into(), app.into(), whole],
                false => vec![whole],
            };
        };
        let with_colons = || {
            let mut whole = whole.clone();
            whole.push(format!(":{line}:{column}"));
            whole
        };
        match self.manner {
            Manner::Goto(_) => vec!["-g".into(), with_colons()],
            Manner::Colons(_) => vec![with_colons()],
            Manner::Line(_) => vec!["--line".into(), line.to_string().into(), whole],
            Manner::Asked => vec![
                "-na".into(),
                app.into(),
                "--args".into(),
                "--line".into(),
                line.to_string().into(),
                "--column".into(),
                column.to_string().into(),
                whole,
            ],
        }
    }
}

#[cfg(target_os = "macos")]
fn place_of(id: &str) -> Option<PathBuf> {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::NSString;

    let workspace = NSWorkspace::sharedWorkspace();
    let url = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(id))?;
    Some(PathBuf::from(url.path()?.to_string()))
}

#[cfg(not(target_os = "macos"))]
fn place_of(_: &str) -> Option<PathBuf> {
    None
}

fn on_this_mac() -> Vec<Outside> {
    let found = KNOWN.iter().filter_map(|known| {
        let app = place_of(known.id)?;
        let has_a_tool = known.tool(&app).is_file();
        has_a_tool.then_some(Outside { known, app })
    });
    found.collect()
}

pub(crate) fn looks_around(cx: &mut App) {
    if cx.has_global::<Outsiders>() {
        return;
    }
    cx.set_global(Outsiders::default());
    let looked = cx.background_spawn(async { on_this_mac() });
    cx.spawn(async move |cx| {
        let found = looked.await;
        cx.update(|cx| knows(found, cx));
    })
    .detach();
}

pub fn knows(found: Vec<Outside>, cx: &mut App) {
    cx.set_global(Outsiders(Arc::new(found)));
}

pub fn of(id: &str, app: PathBuf) -> Option<Outside> {
    let known = KNOWN.iter().find(|known| known.id == id)?;
    Some(Outside { known, app })
}

pub(crate) fn found(last: Option<&str>, cx: &App) -> Vec<Outside> {
    let found = cx.try_global::<Outsiders>().cloned().unwrap_or_default();
    let mut found = Vec::clone(&found.0);
    found.sort_by_key(|outside| Some(outside.known.name) != last);
    found
}

fn run(outside: &Outside, path: &Path, place: Option<(usize, usize)>) -> bool {
    let words = outside.known.words(&outside.app, path, place);
    let words: Option<Vec<&str>> = words.iter().map(|word| word.to_str()).collect();
    let tool = Program::at(outside.known.tool(&outside.app));
    let ran = words.map(|words| tool.output(&words, PATIENCE));
    match ran {
        Some(Ok(_)) => true,
        Some(Err(error)) => {
            tracing::warn!(%error, "a file was not opened in another program");
            false
        }
        None => false,
    }
}

pub(crate) fn opens(
    outside: Outside,
    path: PathBuf,
    place: Option<(usize, usize)>,
    window: &mut Window,
    cx: &mut App,
) {
    let name = outside.known.name;
    let (with, file) = (outside.clone(), path.clone());
    let ran = cx.background_spawn(async move { run(&with, &file, place) });
    window
        .spawn(cx, async move |cx| {
            if ran.await {
                return;
            }
            cx.update(|window, cx| {
                let again = move |window: &mut Window, cx: &mut App| {
                    opens(outside.clone(), path.clone(), place, window, cx);
                };
                let told = Toast::warning(say::code::did_not_open(name)).on_click(again);
                toasts::push(told, window, cx);
            })
            .ok();
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(name: &str, place: Option<(usize, usize)>) -> Vec<String> {
        let known = KNOWN.iter().find(|known| known.name == name).unwrap();
        let path = Path::new("/work/\u{43c}\u{43e}\u{439} shop/lib/a b.dart");
        let app = Path::new("/Applications/Some.app");
        let words = known.words(app, path, place).into_iter();
        words.map(|word| word.into_string().unwrap()).collect()
    }

    #[test]
    fn a_place_is_told_the_way_the_program_understands() {
        let path = "/work/\u{43c}\u{43e}\u{439} shop/lib/a b.dart";
        let place = Some((12, 3));
        assert_eq!(told("VS Code", place), ["-g", &format!("{path}:12:3")]);
        assert_eq!(told("Zed", place), [format!("{path}:12:3")]);
        assert_eq!(told("Xcode", place), ["--line", "12", path]);
        let app = "/Applications/Some.app";
        let studio = ["-na", app, "--args", "--line", "12", "--column", "3", path];
        assert_eq!(told("Android Studio", place), studio);
        assert_eq!(told("Android Studio", None), ["-a", app, path]);
        assert_eq!(told("VS Code", None), [path]);
    }
}
