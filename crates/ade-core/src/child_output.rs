use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::os::fd::{AsRawFd, OwnedFd};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const LOOK: Duration = Duration::from_millis(20);
const SILENT_LOOK: Duration = Duration::from_millis(1);
const GRACE: Duration = Duration::from_secs(1);
const LONGEST_GRACE: Duration = Duration::from_secs(5);
const MOST_AFTER_THE_END: usize = 16 * 1024 * 1024;
const PART: usize = 64 * 1024;
const CLOSED: i32 = -1;

pub fn output_of(command: &mut Command) -> io::Result<Output> {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut heard = ChildOutput::of(&mut child);
    let status = loop {
        if !heard.is_open() {
            break child.wait()?;
        }
        if let Some(status) = child.try_wait()? {
            break status;
        }
        heard.listen(LOOK);
    };
    let (stdout, stderr) = heard.rest();
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub printed: Vec<u8>,
    pub complained: Vec<u8>,
    pub is_too_much: bool,
    pub is_held: bool,
}

pub struct ChildOutput {
    printed: Pipe,
    complained: Pipe,
}

impl ChildOutput {
    pub fn of(child: &mut Child) -> Self {
        Self {
            printed: Pipe::from(child.stdout.take().map(OwnedFd::from)),
            complained: Pipe::from(child.stderr.take().map(OwnedFd::from)),
        }
    }

    #[must_use]
    pub fn at_most(mut self, bytes: usize) -> Self {
        self.printed.most = bytes;
        self.complained.most = bytes;
        self
    }

    pub fn is_too_much(&self) -> bool {
        self.printed.is_too_much || self.complained.is_too_much
    }

    pub fn is_open(&self) -> bool {
        self.printed.end.is_some() || self.complained.end.is_some()
    }

    pub fn printed_so_far(&self) -> usize {
        self.printed.said.len()
    }

    pub fn listen(&mut self, patience: Duration) -> bool {
        if !self.is_open() {
            thread::sleep(patience.min(SILENT_LOOK));
            return false;
        }
        let mut waits = [self.printed.waits(), self.complained.waits()];
        let patience = i32::try_from(patience.as_millis()).unwrap_or(i32::MAX);
        let ready = unsafe { libc::poll(waits.as_mut_ptr(), 2, patience) };
        if ready < 0 {
            if io::Error::last_os_error().kind() != ErrorKind::Interrupted {
                self.printed.end = None;
                self.complained.end = None;
            }
            return true;
        }
        for (pipe, wait) in [&mut self.printed, &mut self.complained]
            .into_iter()
            .zip(waits)
        {
            if wait.revents != 0 {
                pipe.read_a_part();
            }
        }
        ready > 0
    }

    pub fn rest(self) -> (Vec<u8>, Vec<u8>) {
        let said = self.to_the_end();
        (said.printed, said.complained)
    }

    pub fn to_the_end(mut self) -> Said {
        let (ended, before) = (Instant::now(), self.all_so_far());
        while self.is_open() {
            let has_come = self.listen(LOOK);
            let waited = ended.elapsed();
            let is_quiet = !has_come && waited >= GRACE;
            let goes_on_for_ever =
                waited >= LONGEST_GRACE || self.all_so_far() - before >= MOST_AFTER_THE_END;
            if is_quiet || goes_on_for_ever {
                break;
            }
        }
        Said {
            is_too_much: self.is_too_much(),
            is_held: self.is_open(),
            printed: self.printed.said,
            complained: self.complained.said,
        }
    }

    fn all_so_far(&self) -> usize {
        self.printed.said.len() + self.complained.said.len()
    }
}

struct Pipe {
    end: Option<File>,
    said: Vec<u8>,
    most: usize,
    is_too_much: bool,
}

impl From<Option<OwnedFd>> for Pipe {
    fn from(end: Option<OwnedFd>) -> Self {
        Self {
            end: end.map(File::from),
            said: Vec::new(),
            most: usize::MAX,
            is_too_much: false,
        }
    }
}

impl Pipe {
    fn waits(&self) -> libc::pollfd {
        libc::pollfd {
            fd: self.end.as_ref().map_or(CLOSED, AsRawFd::as_raw_fd),
            events: libc::POLLIN,
            revents: 0,
        }
    }

    fn read_a_part(&mut self) {
        let Some(end) = self.end.as_mut() else {
            return;
        };
        let mut part = [0; PART];
        match end.read(&mut part) {
            Ok(0) => self.end = None,
            Ok(count) => {
                let room = self.most - self.said.len();
                self.said.extend_from_slice(&part[..count.min(room)]);
                self.is_too_much |= count > room;
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => self.end = None,
        }
    }
}
