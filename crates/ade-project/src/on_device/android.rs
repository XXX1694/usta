use std::fs;
use std::path::Path;

use super::{Aim, is_plain, within};
use crate::suggest::quote;

const BUILDS: [&str; 2] = ["app/build.gradle.kts", "app/build.gradle"];
const MANIFEST: &str = "app/src/main/AndroidManifest.xml";
const MAIN: &str = "android.intent.action.MAIN";
const LAUNCHER: &str = "android.intent.category.LAUNCHER";
const ACTIVITY: &str = "<activity";
const ENDS: [&str; 2] = ["</activity-alias>", "</activity>"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AndroidApp {
    before: String,
    gradle: &'static str,
    pub package: Option<String>,
    activity: Option<String>,
}

impl AndroidApp {
    pub(super) fn read(root: &Path, folder: &Path) -> Option<Self> {
        let manifest = fs::read_to_string(folder.join(MANIFEST)).ok()?;
        let build = BUILDS
            .iter()
            .find_map(|file| fs::read_to_string(folder.join(file)).ok())
            .unwrap_or_default();
        let build = without_comments(&build);
        let namespace = value_of(&build, "namespace")
            .or_else(|| attribute(&manifest, "package").map(str::to_owned));
        let id = value_of(&build, "applicationId").or_else(|| namespace.clone());
        let package = id.map(|id| format!("{id}{}", debug_suffix(&build).unwrap_or_default()));
        let activity = main_activity(&manifest)
            .and_then(|activity| whole_name(activity, namespace.as_deref()));
        Some(Self {
            before: within(root, folder, String::new()),
            gradle: match folder.join("gradlew").exists() {
                true => "./gradlew",
                false => "gradle",
            },
            package: package.filter(|package| is_plain(package)),
            activity: activity.filter(|activity| is_plain(activity)),
        })
    }

    pub(super) fn line(&self, aim: Aim<'_>) -> String {
        let (serial, adb) = (quote(aim.serial), quote(aim.adb));
        let builds = format!(
            "{}ANDROID_SERIAL={serial} {} installDebug",
            self.before, self.gradle
        );
        match (&self.package, &self.activity) {
            (Some(package), Some(activity)) => {
                format!("{builds} && {adb} -s {serial} shell am start -n {package}/{activity}")
            }
            _ => builds,
        }
    }
}

fn without_comments(build: &str) -> String {
    let kept = build
        .lines()
        .map(|line| line.split_once(" //").map_or(line, |(kept, _)| kept))
        .filter(|line| !line.trim_start().starts_with("//"));
    kept.collect::<Vec<_>>().join("\n")
}

fn quoted_after(text: &str) -> Option<&str> {
    let text = text.trim_start();
    let text = text.strip_prefix('=').unwrap_or(text).trim_start();
    let mark = text
        .chars()
        .next()
        .filter(|mark| ['"', '\''].contains(mark))?;
    text[1..].split(mark).next()
}

fn places<'a>(build: &'a str, name: &'a str) -> impl Iterator<Item = (usize, &'a str)> {
    build.match_indices(name).filter_map(move |(at, _)| {
        let before = build[..at].chars().next_back();
        let is_a_word = before.is_none_or(|letter| !letter.is_alphanumeric() && letter != '.');
        let value = quoted_after(&build[at + name.len()..])?;
        is_a_word.then_some((at, value))
    })
}

fn value_of(build: &str, name: &str) -> Option<String> {
    places(build, name)
        .map(|(_, value)| value.to_owned())
        .next()
}

fn debug_suffix(build: &str) -> Option<String> {
    let of_debug = |at: usize| {
        let before = &build[..at];
        let (debug, release) = (before.rfind("debug"), before.rfind("release"));
        debug.is_some() && debug > release
    };
    places(build, "applicationIdSuffix")
        .find(|(at, _)| of_debug(*at))
        .map(|(_, suffix)| suffix.to_owned())
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.match_indices(name).find_map(|(at, _)| {
        let value = tag[at + name.len()..].trim_start().strip_prefix('=')?;
        quoted_after(value)
    })
}

fn main_activity(manifest: &str) -> Option<&str> {
    manifest.split(ACTIVITY).skip(1).find_map(|rest| {
        let end = ENDS.iter().filter_map(|end| rest.find(end)).min();
        let block = &rest[..end.unwrap_or(rest.len())];
        let starts_it = block.contains(MAIN) && block.contains(LAUNCHER);
        starts_it
            .then(|| attribute(block, "android:name"))
            .flatten()
    })
}

fn whole_name(activity: &str, namespace: Option<&str>) -> Option<String> {
    match (activity.starts_with('.'), activity.contains('.')) {
        (true, _) => namespace.map(|space| format!("{space}{activity}")),
        (false, false) => namespace.map(|space| format!("{space}.{activity}")),
        (false, true) => Some(activity.to_owned()),
    }
}
