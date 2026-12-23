mod tag;

use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use ade_core::time;
use gpui_kit::{App, AppContext as _, Global, Task};

pub(crate) use self::tag::Release;
use self::tag::tag_in;
use crate::{demo, layout_memory, offscreen, prefs};

const CURL: &str = "/usr/bin/curl";
const LATEST: &str = "https://api.github.com/repos/XXX1694/usta/releases/latest";
const PAGE: &str = "https://github.com/XXX1694/usta/releases/latest";
const AGENT: &str = "Usta";
const LONGEST: &str = "10";
const ANSWERED_WITH_AN_ERROR: i32 = 22;
const A_DAY: i64 = 24 * 60 * 60;
const LOOKS_EVERY: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    Answer(String),
    Refused,
    Nobody,
}

pub type Door = Arc<dyn Fn() -> Heard + Send + Sync>;

#[derive(Default)]
struct Watch {
    here: Option<Release>,
    _looks: Option<Task<()>>,
}

impl Global for Watch {}

fn ask_github() -> Heard {
    let asked = Command::new(CURL)
        .args(["-q", "-s", "-f", "--max-time", LONGEST, "--proto", "=https"])
        .args(["-A", AGENT, LATEST])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    match asked {
        Ok(answer) if answer.status.success() => {
            Heard::Answer(String::from_utf8_lossy(&answer.stdout).into_owned())
        }
        Ok(answer) if answer.status.code() == Some(ANSWERED_WITH_AN_ERROR) => Heard::Refused,
        _ => Heard::Nobody,
    }
}

pub(crate) fn door() -> Option<Door> {
    if offscreen::is_driven() {
        let tag = offscreen::pretended_release()?;
        let answer = serde_json::json!({ "tag_name": tag }).to_string();
        return Some(Arc::new(move || Heard::Answer(answer.clone())));
    }
    let program = std::env::current_exe().ok()?;
    demo::bundle_of(&program)?;
    Some(Arc::new(ask_github))
}

pub fn watch(version: &str, build: Option<&str>, door: Door, cx: &mut App) {
    let here = Release::installed(version, build);
    let looks = cx.spawn(async move |cx| {
        loop {
            if cx.update(|cx| is_due(cx)) {
                let door = Arc::clone(&door);
                let heard = cx.background_spawn(async move { door() }).await;
                cx.update(|cx| note(heard, cx));
            }
            cx.background_executor().timer(LOOKS_EVERY).await;
        }
    });
    cx.set_global(Watch {
        here,
        _looks: Some(looks),
    });
}

fn is_due(cx: &App) -> bool {
    let asked = layout_memory::current(cx).release_asked_at;
    let now = time::now().timestamp();
    let is_old = asked.is_none_or(|asked| !(0..A_DAY).contains(&(now - asked)));
    prefs::current(cx).look_for_releases && is_old
}

fn note(heard: Heard, cx: &mut App) {
    if heard == Heard::Nobody {
        return;
    }
    let now = time::now().timestamp();
    layout_memory::change(cx, |kept| {
        kept.release_asked_at = Some(now);
        if let Heard::Answer(answer) = &heard {
            kept.release = tag_in(answer).or(kept.release.take());
        }
    });
    cx.refresh_windows();
}

pub(crate) fn newer(cx: &App) -> Option<Release> {
    let here = cx.try_global::<Watch>()?.here.as_ref()?;
    let tag = layout_memory::current(cx).release?;
    let there = Release::tagged(&tag)?;
    (prefs::current(cx).look_for_releases && there.is_newer_than(here)).then_some(there)
}

pub(crate) fn unread(cx: &App) -> Option<Release> {
    let kept = layout_memory::current(cx);
    newer(cx).filter(|_| kept.release_opened != kept.release)
}

pub(crate) fn open_the_page(cx: &mut App) {
    cx.open_url(PAGE);
    layout_memory::change(cx, |kept| kept.release_opened.clone_from(&kept.release));
    cx.refresh_windows();
}
