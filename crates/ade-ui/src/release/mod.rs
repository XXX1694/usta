mod tag;

use std::io::Read as _;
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
const MOST_BYTES: u64 = 1024 * 1024;
const ANSWERED_WITH_AN_ERROR: i32 = 22;
const ANSWERED_TOO_MUCH: i32 = 63;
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
    let mut asked = Command::new(CURL);
    asked
        .args(["-q", "-s", "-f", "--max-time", LONGEST, "--proto", "=https"])
        .args(["--max-filesize", &MOST_BYTES.to_string()])
        .args(["-A", AGENT, LATEST]);
    heard_from(asked)
}

fn heard_from(mut asked: Command) -> Heard {
    let asked = asked.stdin(Stdio::null()).stderr(Stdio::null());
    let Ok(mut asked) = asked.stdout(Stdio::piped()).spawn() else {
        return Heard::Nobody;
    };
    let mut told = Vec::new();
    if let Some(answer) = asked.stdout.take() {
        answer.take(MOST_BYTES + 1).read_to_end(&mut told).ok();
    }
    let is_too_long = told.len() as u64 > MOST_BYTES;
    if is_too_long {
        asked.kill().ok();
    }
    let ended = asked.wait().ok();
    let code = ended.and_then(|status| status.code());
    match code {
        _ if is_too_long => Heard::Refused,
        Some(0) => Heard::Answer(String::from_utf8_lossy(&told).into_owned()),
        Some(ANSWERED_WITH_AN_ERROR | ANSWERED_TOO_MUCH) => Heard::Refused,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn says(script: &str) -> Heard {
        let mut asked = Command::new("/bin/sh");
        asked.args(["-c", script]);
        heard_from(asked)
    }

    #[test]
    fn an_answer_is_read_up_to_its_limit() {
        assert_eq!(says("printf hello"), Heard::Answer("hello".to_owned()));
        assert_eq!(says("exit 22"), Heard::Refused);
        assert_eq!(says("exit 6"), Heard::Nobody);
        let long = "/usr/bin/head -c 3000000 /dev/zero";
        assert_eq!(says(long), Heard::Refused, "no version is that long");
        assert_eq!(says("exec /usr/bin/yes"), Heard::Refused);
    }
}
