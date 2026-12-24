use std::io::{self, ErrorKind, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(40);
const WATCHFUL: Duration = Duration::from_millis(10);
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

    pub(crate) fn since(&self, begun: Instant) -> Self {
        Self {
            length: self.length.saturating_sub(begun.elapsed()),
            is_ended: Arc::clone(&self.is_ended),
        }
    }

    fn is_over(&self, begun: Instant) -> bool {
        self.is_ended.load(Ordering::SeqCst) || begun.elapsed() >= self.length
    }
}

pub(crate) enum Ended {
    Itself(Output),
    TooLate,
    Disturbed,
}

pub(crate) fn output_within(command: &mut Command, limit: &Limit) -> io::Result<Option<Output>> {
    Ok(match output_while(command, limit, || true)? {
        Ended::Itself(output) => Some(output),
        Ended::TooLate | Ended::Disturbed => None,
    })
}

pub(crate) fn told_within(command: &mut Command, limit: &Limit) -> io::Result<Option<Output>> {
    Ok(
        match watched(command.stdout(Stdio::piped()), limit, || true)? {
            Ended::Itself(output) => Some(output),
            Ended::TooLate | Ended::Disturbed => None,
        },
    )
}

pub(crate) fn output_while(
    command: &mut Command,
    limit: &Limit,
    is_alone: impl FnMut() -> bool,
) -> io::Result<Ended> {
    watched(command.stdout(Stdio::null()), limit, is_alone)
}

fn watched(
    command: &mut Command,
    limit: &Limit,
    mut is_alone: impl FnMut() -> bool,
) -> io::Result<Ended> {
    lead_a_session(command);
    let mut child = command.stderr(Stdio::piped()).spawn()?;
    let told = child.stdout.take().map(Complaints::gather);
    let complaints = child.stderr.take().map(Complaints::gather);
    let begun = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if !is_alone() {
            child.kill()?;
            stop(&mut child)?;
            return Ok(Ended::Disturbed);
        }
        if limit.is_over(begun) {
            stop(&mut child)?;
            return Ok(Ended::TooLate);
        }
        thread::sleep(WATCHFUL);
    };
    let stderr = complaints
        .filter(|_| !status.success())
        .map(Complaints::so_far)
        .unwrap_or_default();
    Ok(Ended::Itself(Output {
        status,
        stdout: told.map(Complaints::so_far).unwrap_or_default(),
        stderr,
    }))
}

fn lead_a_session(command: &mut Command) {
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

fn stop(child: &mut Child) -> io::Result<()> {
    let group = child.id();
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
    fn gather(mut pipe: impl Read + Send + 'static) -> Self {
        let text = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&text);
        let reader = thread::spawn(move || {
            let mut chunk = [0_u8; 4096];
            loop {
                match pipe.read(&mut chunk) {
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
