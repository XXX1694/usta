mod acts;
mod ahead;
mod asks;
mod begin;
pub mod count;
mod flight;
mod frame;
mod hands;
mod known;
mod network;
mod offered;
mod stage;
mod stays;
mod told;
mod turn;
mod update;
mod window;

use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use ade_core::ChildOutput;
use ade_release::Web;

pub(crate) use self::acts::look_now;
use self::acts::perform;
pub(crate) use self::ahead::goes_in_at_the_end;
pub(crate) use self::begin::{finish, learns_the_version, looks_after_a_new_version};
pub(crate) use self::flight::steps_of_a_fall;
pub(crate) use self::frame::frame;
pub use self::hands::{Brought, Hands, Way};
pub(crate) use self::known::{here, turns};
pub use self::offered::Offered;
pub(crate) use self::offered::{
    flying, has_its_sign, has_room, is_falling, is_on_its_way, lands_at, offered,
    place_of_the_sign, setting, sign, takes, words,
};
pub(crate) use self::stays::begins_here;
pub use self::stays::{BEATS_EVERY, PROVES_ITSELF, begins, has_its_history, shows_that_it_lives};
pub(crate) use self::turn::claimed_in_turn;
pub(crate) use self::update::update;
pub use self::update::watch;
pub(crate) use self::window::{open as tells_what_is_new, puts_off};
use crate::{demo, offscreen};

const CURL: &str = "/usr/bin/curl";
const GITHUB: &str = "https://api.github.com/repos/XXX1694/usta/releases/latest";
const PRETENDED: &str = "latest";
const AGENT: &str = "Usta";
const LONGEST: &str = "10";
const MOST_BYTES: usize = 1024 * 1024;
const LOOK: Duration = Duration::from_millis(20);
const ANSWERED_WITH_AN_ERROR: i32 = 22;
const ANSWERED_TOO_MUCH: i32 = 63;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    Answer(String),
    Refused,
    Nobody,
}

pub type Door = Arc<dyn Fn() -> Heard + Send + Sync>;

fn ask(address: &str, speaks: &str) -> Heard {
    let mut asked = Command::new(CURL);
    asked
        .args(["-q", "-s", "-f", "--max-time", LONGEST, "--proto", speaks])
        .args(["--max-filesize", &MOST_BYTES.to_string()])
        .args(["-A", AGENT, address]);
    heard_from(asked)
}

fn heard_from(mut asked: Command) -> Heard {
    let asked = asked.stdin(Stdio::null()).stderr(Stdio::null());
    let Ok(mut asked) = asked.stdout(Stdio::piped()).spawn() else {
        return Heard::Nobody;
    };
    let mut heard = ChildOutput::of(&mut asked);
    let is_too_long = |heard: &ChildOutput| heard.printed_so_far() > MOST_BYTES;
    while !is_too_long(&heard) && matches!(asked.try_wait(), Ok(None)) {
        heard.listen(LOOK);
    }
    if is_too_long(&heard) {
        asked.kill().ok();
    }
    let ended = asked.wait().ok();
    let (told, _) = heard.rest();
    let is_too_long = told.len() > MOST_BYTES;
    let code = ended.and_then(|status| status.code());
    match code {
        _ if is_too_long => Heard::Refused,
        Some(0) => Heard::Answer(String::from_utf8_lossy(&told).into_owned()),
        Some(ANSWERED_WITH_AN_ERROR | ANSWERED_TOO_MUCH) => Heard::Refused,
        _ => Heard::Nobody,
    }
}

pub(crate) fn door() -> Option<Door> {
    if let Some(web) = offscreen::pretended_web() {
        return Some(Arc::new(move || {
            ask(&format!("{}{PRETENDED}", web.home), web.speaks)
        }));
    }
    if offscreen::is_driven() {
        let tag = offscreen::pretended_release()?;
        let answer = serde_json::json!({ "tag_name": tag }).to_string();
        return Some(Arc::new(move || Heard::Answer(answer.clone())));
    }
    let program = std::env::current_exe().ok()?;
    demo::bundle_of(&program)?;
    Some(Arc::new(|| ask(GITHUB, Web::github().speaks)))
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

    #[test]
    fn a_pipe_somebody_took_along_does_not_hold_the_question_for_ever() {
        let begun = std::time::Instant::now();
        let heard = says("printf hello; sleep 30 &");
        assert_eq!(heard, Heard::Answer("hello".to_owned()));
        assert!(begun.elapsed().as_secs() < 15);
    }
}
