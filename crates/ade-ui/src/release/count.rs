use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ade_core::counted::Mark;
use ade_core::time;
use ade_release::{Release, Signer, Web, plist_value};
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Global, TestSupportExt, Window, div};

use super::{AGENT, CURL, Heard, LONGEST, MOST_BYTES, heard_from};
use crate::launch::Launch;
use crate::tokens::{Type, space};
use crate::{demo, ids, layout_memory, offscreen, prefs};

const TAG: &str = "usage";
const INFO: &str = "Contents/Info.plist";
const BUILD: &str = "CFBundleVersion";
const BUILT_HERE: &str = "target/bundle/Usta.app";
const NOT_A_PERSON: [&str; 4] = ["USTA_NOT_COUNTED", "USTA_SESSION", "CLAUDECODE", "CI"];
const MOST_TURNS: &str = "3";
const LOOKS_EVERY: Duration = Duration::from_secs(60);
pub const PAGE: &str = "https://github.com/XXX1694/usta/tree/stats";

#[derive(Clone)]
pub struct Counts {
    pub is_official: Arc<dyn Fn() -> bool + Send + Sync>,
    pub adds: Arc<dyn Fn(Mark) -> bool + Send + Sync>,
    pub adds_the_version: Arc<dyn Fn(String) -> bool + Send + Sync>,
}

struct Counting;

impl Global for Counting {}

struct ToldOnHome;

impl Global for ToldOnHome {}

pub(crate) fn begin(launch: &Launch, cx: &mut App) {
    let program = std::env::current_exe().ok();
    let Some(bundle) = program.and_then(|program| demo::bundle_of(&program)) else {
        return;
    };
    let is_set = |name: &str| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    let is_a_person = is_opened_by_a_person(launch, is_set, offscreen::is_driven());
    if is_a_person && came_from_a_tag(&bundle) {
        let counts = Counts {
            is_official: Arc::new(move || is_official(&bundle)),
            adds: Arc::new(add),
            adds_the_version: Arc::new(add_the_version),
        };
        count(counts, cx);
    }
}

fn is_opened_by_a_person(launch: &Launch, is_set: impl Fn(&str) -> bool, is_driven: bool) -> bool {
    let usual = Launch {
        projects: launch.projects.clone(),
        ..Launch::default()
    };
    *launch == usual && !is_driven && !NOT_A_PERSON.into_iter().any(is_set)
}

fn came_from_a_tag(bundle: &Path) -> bool {
    let info = fs::read_to_string(bundle.join(INFO)).unwrap_or_default();
    let build = plist_value(&info, BUILD);
    let has_its_number = build.is_some_and(|build| build.parse::<u64>().is_ok());
    has_its_number && !bundle.ends_with(BUILT_HERE)
}

fn is_official(bundle: &Path) -> bool {
    came_from_a_tag(bundle) && Signer::usta().has_signed(bundle)
}

fn address_of(file: &str) -> String {
    let Web { home, .. } = Web::github();
    format!("{home}{TAG}/{file}")
}

fn version_file(tag: &str) -> String {
    format!("v{tag}.txt")
}

fn asks_for(file: &str) -> Command {
    let Web { speaks, .. } = Web::github();
    let mut asked = Command::new(CURL);
    asked
        .args(["-q", "-s", "-f", "-L", "--max-redirs", MOST_TURNS])
        .args(["--proto", speaks, "--proto-redir", speaks])
        .args(["--max-time", LONGEST])
        .args(["--max-filesize", &MOST_BYTES.to_string()])
        .args(["-A", AGENT])
        .arg(address_of(file));
    asked
}

fn add(mark: Mark) -> bool {
    matches!(heard_from(asks_for(mark.file())), Heard::Answer(_))
}

fn add_the_version(tag: String) -> bool {
    matches!(heard_from(asks_for(&version_file(&tag))), Heard::Answer(_))
}

pub fn count(counts: Counts, cx: &mut App) {
    cx.set_global(Counting);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(LOOKS_EVERY).await;
            let owed = cx.update(|cx| owed(cx));
            let version = cx.update(|cx| owed_version(cx));
            if owed.is_empty() && version.is_none() {
                continue;
            }
            let is_official = Arc::clone(&counts.is_official);
            if !cx.background_spawn(async move { is_official() }).await {
                cx.update(|cx| {
                    cx.remove_global::<Counting>();
                    cx.refresh_windows();
                });
                return;
            }
            let mut failed = false;
            for mark in cx.update(takes_the_day) {
                if !cx.update(|cx| is_on(cx)) {
                    failed = true;
                    break;
                }
                let adds = Arc::clone(&counts.adds);
                if !cx.background_spawn(async move { adds(mark) }).await {
                    failed = true;
                    break;
                }
                cx.update(|cx| note(mark, cx));
            }
            if failed {
                continue;
            }
            if let Some(tag) = version {
                if !cx.update(|cx| is_on(cx)) {
                    continue;
                }
                let adds = Arc::clone(&counts.adds_the_version);
                let same = tag.clone();
                if cx.background_spawn(async move { adds(same) }).await {
                    cx.update(|cx| note_the_version(tag, cx));
                }
            }
        }
    })
    .detach();
}

fn owed(cx: &App) -> Vec<Mark> {
    if !is_on(cx) || cx.active_window().is_none() {
        return Vec::new();
    }
    layout_memory::current(cx).counted.owes(time::now())
}

fn owed_version(cx: &App) -> Option<String> {
    if !is_on(cx) || cx.active_window().is_none() {
        return None;
    }
    let tag = super::here(cx)
        .or_else(here_from_the_bundle)
        .map(|here| here.tag())?;
    layout_memory::current(cx)
        .counted
        .owes_the_version(&tag)
        .then_some(tag)
}

fn here_from_the_bundle() -> Option<Release> {
    let program = std::env::current_exe().ok()?;
    let bundle = demo::bundle_of(&program)?;
    let info = fs::read_to_string(bundle.join(INFO)).ok()?;
    let version = plist_value(&info, "CFBundleShortVersionString")?;
    let build = plist_value(&info, BUILD);
    Release::installed(&version, build.as_deref())
}

fn takes_the_day(cx: &mut App) -> Vec<Mark> {
    let owed = owed(cx);
    if !owed.is_empty() {
        note(Mark::Day, cx);
    }
    owed
}

fn note(mark: Mark, cx: &mut App) {
    layout_memory::change(cx, |kept| kept.counted.note(mark, time::now()));
}

fn note_the_version(tag: String, cx: &mut App) {
    layout_memory::change(cx, |kept| kept.counted.note_the_version(tag));
}

fn is_on(cx: &App) -> bool {
    prefs::read(cx).counts_me && prefs::fault(cx).is_none()
}

pub(crate) fn say_it_on_home(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    if !counts(cx) {
        return None;
    }
    let first = is_to_tell(cx);
    if !first && !cx.has_global::<ToldOnHome>() {
        return None;
    }
    if first {
        cx.set_global(ToldOnHome);
        window.defer(cx, |_, cx| has_told(cx));
    }
    Some(
        div()
            .w_full()
            .pt(space::S4)
            .text_center()
            .child(told(cx))
            .into_any_element(),
    )
}

pub(crate) fn counts(cx: &App) -> bool {
    cx.has_global::<Counting>() && is_on(cx)
}

pub(crate) fn is_to_tell(cx: &App) -> bool {
    counts(cx) && layout_memory::current(cx).counted.told_at.is_none()
}

pub(crate) fn has_told(cx: &mut App) {
    if is_to_tell(cx) {
        let now = time::now().timestamp();
        layout_memory::change(cx, |kept| kept.counted.told_at = Some(now));
    }
}

pub(crate) fn told(cx: &App) -> impl IntoElement + use<> {
    div()
        .id(ids::COUNT_TOLD)
        .type_caption()
        .text_color(cx.theme().muted_foreground)
        .child(say::open_count::told())
        .test_support()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts");

    fn launch(arguments: &[&str]) -> Launch {
        Launch::from_args(arguments.iter().map(|it| (*it).to_owned())).unwrap()
    }

    fn nothing(_: &str) -> bool {
        false
    }

    fn put(bundle: &Path, version: &str, build: &str) {
        let mut told = Command::new("/bin/sh");
        told.arg(format!("{SCRIPTS}/release/info-plist.sh"));
        let info = told.args([version, build]).output().unwrap().stdout;
        fs::create_dir_all(bundle.join("Contents")).unwrap();
        fs::write(bundle.join(INFO), info).unwrap();
    }

    #[test]
    fn a_smoke_a_demo_a_gallery_and_other_data_are_not_a_person() {
        assert!(is_opened_by_a_person(&launch(&[]), nothing, false));
        let with_a_folder = launch(&["/work/harbor"]);
        assert!(is_opened_by_a_person(&with_a_folder, nothing, false));
        for trial in [
            &["--smoke"][..],
            &["--demo"],
            &["--gallery"],
            &["--data", "/tmp/usta/test.db"],
            &["--write-sounds", "/tmp/usta"],
        ] {
            let trial = launch(trial);
            assert!(!is_opened_by_a_person(&trial, nothing, false), "{trial:?}");
        }
    }

    #[test]
    fn a_driven_window_is_not_a_person() {
        assert!(!is_opened_by_a_person(&launch(&[]), nothing, true));
    }

    #[test]
    fn an_agent_a_robot_and_whoever_asks_not_to_be_counted_are_not_a_person() {
        for name in ["USTA_NOT_COUNTED", "USTA_SESSION", "CLAUDECODE", "CI"] {
            let is_set = |asked: &str| asked == name;
            assert!(
                !is_opened_by_a_person(&launch(&[]), is_set, false),
                "{name}"
            );
        }
        let is_set = |asked: &str| asked == "HOME";
        assert!(is_opened_by_a_person(&launch(&[]), is_set, false));
    }

    #[test]
    fn a_build_from_the_sources_did_not_come_from_a_tag() {
        let script = fs::read_to_string(format!("{SCRIPTS}/bundle-macos.sh")).unwrap();
        assert!(script.contains("build=\"${USTA_BUILD:-$version}\""));
        assert!(script.contains("out=\"$root/target/bundle\""));
        let folder = tempfile::tempdir().unwrap();
        let installed = folder.path().join("Usta.app");
        assert!(!came_from_a_tag(&installed), "there is none");
        put(&installed, "0.9.0", "0.9.0");
        assert!(!came_from_a_tag(&installed), "built without a tag");
        put(&installed, "0.9.0", "36");
        assert!(came_from_a_tag(&installed));
        let built = folder.path().join(BUILT_HERE);
        put(&built, "0.9.0", "36");
        assert!(!came_from_a_tag(&built), "where a release is made");
    }

    #[test]
    fn a_bundle_with_a_number_and_without_the_signature_of_usta_is_not_official() {
        let folder = tempfile::tempdir().unwrap();
        let bundle = folder.path().join("Usta.app");
        put(&bundle, "0.9.0", "36");
        assert!(came_from_a_tag(&bundle) && !is_official(&bundle));
    }

    #[test]
    fn a_test_and_a_program_without_a_bundle_are_not_even_asked() {
        let test = std::env::current_exe().unwrap();
        assert_eq!(demo::bundle_of(&test), None);
        let built = Path::new("/work/usta/target/release/ade-ui");
        assert_eq!(demo::bundle_of(built), None);
    }

    fn wanted(address: &str) -> [&str; 17] {
        [
            "-q",
            "-s",
            "-f",
            "-L",
            "--max-redirs",
            "3",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            "10",
            "--max-filesize",
            "1048576",
            "-A",
            "Usta",
            address,
        ]
    }

    #[test]
    fn a_request_is_the_name_of_one_file_and_says_nothing_of_the_person() {
        for mark in Mark::ALL {
            let asked = asks_for(mark.file());
            let said: Vec<_> = asked.get_args().filter_map(|it| it.to_str()).collect();
            let address = address_of(mark.file());
            assert_eq!(said, wanted(&address));
            assert_eq!(asked.get_envs().count(), 0);
            assert!(
                address.starts_with("https://github.com/XXX1694/usta/releases/download/usage/"),
                "{address}"
            );
        }
    }

    #[test]
    fn a_version_is_a_file_of_its_tag_on_the_same_release() {
        assert_eq!(version_file("0.12.0-beta.39"), "v0.12.0-beta.39.txt");
        let address = address_of(&version_file("0.12.0-beta.39"));
        let asked = asks_for(&version_file("0.12.0-beta.39"));
        let said: Vec<_> = asked.get_args().filter_map(|it| it.to_str()).collect();
        assert_eq!(said, wanted(&address));
        assert_eq!(
            address,
            "https://github.com/XXX1694/usta/releases/download/usage/v0.12.0-beta.39.txt"
        );
    }
}
