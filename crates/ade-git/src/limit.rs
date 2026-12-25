use std::io::{self, ErrorKind, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStderr, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
use crate::processes;

const POLL: Duration = Duration::from_millis(40);
const WATCHFUL: Duration = Duration::from_millis(10);
const ALONE: Duration = Duration::from_secs(2);
const UNTIL_IT_STANDS: Duration = Duration::from_millis(2);
const MAY_WRITE_ON: Duration = Duration::from_secs(60);
const GRACE: Duration = Duration::from_secs(5);
const DRAIN: Duration = Duration::from_secs(1);
const PROBE: i32 = 0;

#[derive(Clone, Debug)]
pub struct Limit {
    length: Duration,
    is_ended: Arc<AtomicBool>,
}

impl Limit {
    pub fn of(length: Duration) -> Self {
        Self {
            length,
            is_ended: Arc::default(),
        }
    }

    pub fn end(&self) {
        self.is_ended.store(true, Ordering::SeqCst);
    }

    pub(crate) fn length(&self) -> Duration {
        self.length
    }

    fn is_over(&self, begun: Instant) -> bool {
        self.is_ended.load(Ordering::SeqCst) || begun.elapsed() >= self.length
    }
}

pub(crate) trait Watch {
    fn begins(&mut self, leader: u32);
    fn is_alone(&mut self) -> bool;
    fn writes(&self) -> bool;
}

struct Nobody;

impl Watch for Nobody {
    fn begins(&mut self, _: u32) {}

    fn is_alone(&mut self) -> bool {
        true
    }

    fn writes(&self) -> bool {
        false
    }
}

pub(crate) enum Ended {
    Itself(Output),
    TooLate,
    Disturbed,
}

pub(crate) fn output_within(command: &mut Command, limit: &Limit) -> io::Result<Option<Output>> {
    Ok(match output_while(command, limit, &mut Nobody)? {
        Ended::Itself(output) => Some(output),
        Ended::TooLate | Ended::Disturbed => None,
    })
}

pub(crate) fn output_while(
    command: &mut Command,
    limit: &Limit,
    watch: &mut impl Watch,
) -> io::Result<Ended> {
    lead_a_session_that_can_be_interrupted(command);
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    watch.begins(child.id());
    let complaints = child.stderr.take().map(Complaints::gather);
    let begun = Instant::now();
    let mut stops: Option<(Ended, Instant)> = None;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if stops.is_none() {
            let why = match watch.is_alone() {
                false => Some(Ended::Disturbed),
                true => limit.is_over(begun).then_some(Ended::TooLate),
            };
            stops = why.map(|why| (why, Instant::now()));
        }
        if let Some((why, since)) = stops.take() {
            let is_free = || !watch.writes() || since.elapsed() >= MAY_WRITE_ON;
            if is_free() {
                let whom = match why {
                    Ended::Disturbed => Whom::All,
                    _ => Whom::Git,
                };
                holds_still(&child, whom);
                if is_free() {
                    if whom == Whom::All {
                        goes_no_further(child.id());
                    }
                    stop(&mut child)?;
                    return Ok(why);
                }
                goes_on(&child, whom);
            }
            stops = Some((why, since));
        }
        thread::sleep(WATCHFUL);
    };
    let stderr = complaints
        .filter(|_| !status.success())
        .map(Complaints::so_far)
        .unwrap_or_default();
    Ok(Ended::Itself(Output {
        status,
        stdout: Vec::new(),
        stderr,
    }))
}

fn lead_a_session_that_can_be_interrupted(command: &mut Command) {
    ade_core::ready_to_fork();
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            if libc::signal(libc::SIGINT, libc::SIG_DFL) == libc::SIG_ERR {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

fn stop(child: &mut Child) -> io::Result<()> {
    let group = child.id();
    ends_first(child)?;
    signal(group, libc::SIGINT);
    let deadline = Instant::now() + GRACE;
    while Instant::now() < deadline {
        let reaped = child.try_wait()?.is_some();
        if reaped && !signal(group, PROBE) {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    signal(group, libc::SIGKILL);
    child.kill()?;
    child.wait().map(|_| ())
}

#[cfg(target_os = "macos")]
fn goes_no_further(leader: u32) {
    let hear = |all: &[i32], signal| {
        for process in all {
            unsafe { libc::kill(*process, signal) };
        }
    };
    let deadline = Instant::now() + GRACE;
    let mut told = Vec::new();
    while Instant::now() < deadline {
        let (gits, others): (Vec<i32>, Vec<i32>) = all_stand_still(leader)
            .into_iter()
            .partition(|process| processes::is_git(*process));
        hear(&others, libc::SIGKILL);
        hear(&gits, libc::SIGTERM);
        hear(&gits, libc::SIGCONT);
        if others.is_empty() && gits == told {
            return;
        }
        told = gits;
        thread::sleep(UNTIL_IT_STANDS);
    }
}

#[cfg(target_os = "macos")]
fn all_stand_still(leader: u32) -> Vec<i32> {
    let mut known = Vec::new();
    loop {
        signal(leader, libc::SIGSTOP);
        let mut all = processes::of_group(leader);
        all.sort_unstable();
        if all == known {
            return all;
        }
        known = all;
    }
}

#[cfg(not(target_os = "macos"))]
fn goes_no_further(leader: u32) {
    signal(leader, libc::SIGCONT);
}

fn tell(child: &Child, signal: i32) {
    if let Ok(leader) = i32::try_from(child.id()) {
        unsafe { libc::kill(leader, signal) };
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Whom {
    Git,
    All,
}

fn holds_still(child: &Child, whom: Whom) {
    hears(child, whom, libc::SIGSTOP);
    thread::sleep(UNTIL_IT_STANDS);
}

fn goes_on(child: &Child, whom: Whom) {
    hears(child, whom, libc::SIGCONT);
}

fn hears(child: &Child, whom: Whom, told: i32) {
    match whom {
        Whom::Git => tell(child, told),
        Whom::All => {
            signal(child.id(), told);
        }
    }
}

fn ends_first(child: &mut Child) -> io::Result<()> {
    tell(child, libc::SIGINT);
    goes_on(child, Whom::Git);
    let deadline = Instant::now() + ALONE;
    while child.try_wait()?.is_none() && Instant::now() < deadline {
        thread::sleep(WATCHFUL);
    }
    Ok(())
}

fn signal(group: u32, signal: i32) -> bool {
    i32::try_from(group)
        .ok()
        .filter(|group| *group > 1)
        .is_some_and(|group| unsafe { libc::killpg(group, signal) } == 0)
}

struct Complaints {
    text: Arc<Mutex<Vec<u8>>>,
    reader: JoinHandle<()>,
}

impl Complaints {
    fn gather(mut stderr: ChildStderr) -> Self {
        let text = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&text);
        let reader = thread::spawn(move || {
            let mut chunk = [0_u8; 4096];
            loop {
                match stderr.read(&mut chunk) {
                    Ok(0) => return,
                    Ok(count) => locked(&kept).extend_from_slice(&chunk[..count]),
                    Err(error) if error.kind() == ErrorKind::Interrupted => {}
                    Err(_) => return,
                }
            }
        });
        Self { text, reader }
    }

    fn so_far(self) -> Vec<u8> {
        let deadline = Instant::now() + DRAIN;
        while !self.reader.is_finished() && Instant::now() < deadline {
            thread::sleep(POLL);
        }
        std::mem::take(&mut *locked(&self.text))
    }
}

fn locked(text: &Mutex<Vec<u8>>) -> MutexGuard<'_, Vec<u8>> {
    text.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_millis(300);
    const ENDS_ITSELF: Duration = Duration::from_secs(60);

    fn takes(limit: &Limit) -> (bool, Duration) {
        let mut sleeps = Command::new("/bin/sleep");
        sleeps.arg(ENDS_ITSELF.as_secs().to_string());
        let begun = Instant::now();
        let ended = output_within(&mut sleeps, limit).unwrap();
        (ended.is_none(), begun.elapsed())
    }

    #[test]
    fn a_limit_ends_by_the_clock_when_nobody_ends_it() {
        let (is_too_late, took) = takes(&Limit::of(SHORT));
        assert!(is_too_late, "it ended itself after {took:?}");
        assert!(took >= SHORT && took < ENDS_ITSELF, "{took:?}");
    }

    #[test]
    fn a_limit_ends_at_once_when_somebody_ends_it() {
        let limit = Limit::of(ENDS_ITSELF * 10);
        limit.end();
        let (is_too_late, took) = takes(&limit);
        assert!(is_too_late && took < ENDS_ITSELF, "{took:?}");
    }

    struct WritesFor(Instant, Duration);

    impl Watch for WritesFor {
        fn begins(&mut self, _: u32) {}

        fn is_alone(&mut self) -> bool {
            true
        }

        fn writes(&self) -> bool {
            self.0.elapsed() < self.1
        }
    }

    #[test]
    fn a_git_that_writes_is_never_made_to_stand_still() {
        let folder = tempfile::tempdir().unwrap();
        let told = folder.path().join("told");
        let does = "trap 'echo went on >> \"$0\"' CONT; while :; do sleep 0.02; done";
        let mut command = Command::new("/bin/sh");
        command.args(["-c", does]).arg(&told);
        let limit = Limit::of(Duration::from_millis(300));
        let begun = Instant::now();
        let mut watch = WritesFor(begun, Duration::from_millis(1_200));
        let ended = output_while(&mut command, &limit, &mut watch).unwrap();
        assert!(matches!(ended, Ended::TooLate));
        assert!(begun.elapsed() >= Duration::from_millis(1_200));
        let told = std::fs::read_to_string(&told).unwrap_or_default();
        assert!(
            told.lines().count() <= 1,
            "it was held again and again: {told}"
        );
    }

    struct UntilSomebodyComes(std::path::PathBuf);

    impl Watch for UntilSomebodyComes {
        fn begins(&mut self, _: u32) {}

        fn is_alone(&mut self) -> bool {
            !self.0.exists()
        }

        fn writes(&self) -> bool {
            false
        }
    }

    #[test]
    fn nothing_takes_a_further_step_once_somebody_came() {
        let folder = tempfile::tempdir().unwrap();
        let place = |name: &str| folder.path().join(name);
        let tests = "trap 'exit 1' INT\ntouch came\nwhile :; do sleep 0.02; done\n";
        std::fs::write(place("tests.sh"), tests).unwrap();
        std::fs::write(place("check.sh"), "sh tests.sh\ntouch went-on\n").unwrap();
        let mut git = Command::new("git");
        git.args(["-c", "alias.checks=!sh check.sh", "checks"]);
        git.current_dir(folder.path());
        let mut watch = UntilSomebodyComes(place("came"));
        let ended = output_while(&mut git, &Limit::of(ENDS_ITSELF), &mut watch).unwrap();
        assert!(matches!(ended, Ended::Disturbed));
        assert!(!place("went-on").exists(), "the check went on");
    }
}
