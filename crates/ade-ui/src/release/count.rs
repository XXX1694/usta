use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ade_core::counted::Mark;
use ade_core::time;
use ade_release::Web;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Global, Task, TestSupportExt, div};

use super::{AGENT, CURL, Heard, LONGEST, MOST_BYTES, heard_from};
use crate::launch::Launch;
use crate::tokens::Type;
use crate::{demo, ids, layout_memory, offscreen, prefs};

const TAG: &str = "usage";
const MOST_TURNS: &str = "3";
const LOOKS_EVERY: Duration = Duration::from_secs(60);
pub const PAGE: &str = "https://github.com/XXX1694/usta/tree/stats";

pub type Adds = Arc<dyn Fn(Mark) -> bool + Send + Sync>;

struct Counter {
    _counts: Task<()>,
}

impl Global for Counter {}

pub(crate) fn begin(launch: &Launch, cx: &mut App) {
    let program = std::env::current_exe().ok();
    if program.is_some_and(|program| is_real(launch, &program, offscreen::is_driven())) {
        count(Arc::new(add), cx);
    }
}

fn is_real(launch: &Launch, program: &Path, is_driven: bool) -> bool {
    let is_a_trial = launch.demo || launch.smoke || launch.gallery || launch.data.is_some();
    !is_a_trial && !is_driven && demo::bundle_of(program).is_some()
}

fn asks_for(mark: Mark) -> Command {
    let Web { home, speaks } = Web::github();
    let mut asked = Command::new(CURL);
    asked
        .args(["-q", "-s", "-f", "-L", "--max-redirs", MOST_TURNS])
        .args(["--proto", speaks, "--proto-redir", speaks])
        .args(["--max-time", LONGEST])
        .args(["--max-filesize", &MOST_BYTES.to_string()])
        .args(["-A", AGENT])
        .arg(format!("{home}{TAG}/{}", mark.file()));
    asked
}

fn add(mark: Mark) -> bool {
    matches!(heard_from(asks_for(mark)), Heard::Answer(_))
}

pub fn count(adds: Adds, cx: &mut App) {
    let counts = cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(LOOKS_EVERY).await;
            for mark in cx.update(takes_the_day) {
                if !cx.update(|cx| is_on(cx)) {
                    break;
                }
                let adds = Arc::clone(&adds);
                if !cx.background_spawn(async move { adds(mark) }).await {
                    break;
                }
                cx.update(|cx| note(mark, cx));
            }
        }
    });
    cx.set_global(Counter { _counts: counts });
}

fn takes_the_day(cx: &mut App) -> Vec<Mark> {
    if !is_on(cx) || cx.active_window().is_none() {
        return Vec::new();
    }
    let owed = layout_memory::current(cx).counted.owes(time::now());
    if !owed.is_empty() {
        note(Mark::Day, cx);
    }
    owed
}

fn note(mark: Mark, cx: &mut App) {
    layout_memory::change(cx, |kept| kept.counted.note(mark, time::now()));
}

fn is_on(cx: &App) -> bool {
    prefs::read(cx).counts_me && prefs::fault(cx).is_none()
}

pub(crate) fn counts(cx: &App) -> bool {
    cx.has_global::<Counter>() && is_on(cx)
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

    const INSTALLED: &str = "/Applications/Usta.app/Contents/MacOS/Usta";

    fn launch(arguments: &[&str]) -> Launch {
        Launch::from_args(arguments.iter().map(|it| (*it).to_owned())).unwrap()
    }

    #[test]
    fn only_an_installed_usta_with_a_window_for_a_person_is_counted() {
        let installed = Path::new(INSTALLED);
        assert!(is_real(&launch(&[]), installed, false));
        assert!(is_real(&launch(&["/work/harbor"]), installed, false));
        assert!(!is_real(&launch(&[]), installed, true), "driven");
        for trial in [
            &["--demo"][..],
            &["--smoke"],
            &["--gallery"],
            &["--data", "/tmp/usta/test.db"],
        ] {
            assert!(!is_real(&launch(trial), installed, false), "{trial:?}");
        }
        let tests = std::env::current_exe().unwrap();
        assert!(!is_real(&launch(&[]), &tests, false), "a test");
        let built = Path::new("/work/usta/target/release/ade-ui");
        assert!(!is_real(&launch(&[]), built, false), "no bundle");
    }

    #[test]
    fn a_request_is_the_name_of_one_file_and_says_nothing_of_the_person() {
        for mark in Mark::ALL {
            let asked = asks_for(mark);
            let said: Vec<_> = asked.get_args().filter_map(|it| it.to_str()).collect();
            let address = format!(
                "https://github.com/XXX1694/usta/releases/download/usage/{}",
                mark.file()
            );
            let wanted = [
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
                &address,
            ];
            assert_eq!(said, wanted);
            assert_eq!(asked.get_envs().count(), 0);
        }
    }
}
