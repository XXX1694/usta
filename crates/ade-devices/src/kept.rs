use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

use ade_core::takes_nothing_along;

use crate::error::DeviceError;

pub(crate) struct Kept {
    child: Child,
    asks: ChildStdin,
    answers: Receiver<String>,
}

impl Kept {
    pub(crate) fn start(mut command: Command) -> Result<Self, DeviceError> {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = takes_nothing_along(&mut command).spawn()?;
        let (Some(asks), Some(answers)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(DeviceError::Io(ErrorKind::BrokenPipe.into()));
        };
        Ok(Self {
            child,
            asks,
            answers: lines_of(answers),
        })
    }

    pub(crate) fn tell(&mut self, bytes: &[u8]) -> Result<(), DeviceError> {
        self.asks.write_all(bytes)?;
        self.asks.flush()?;
        Ok(())
    }

    pub(crate) fn answer(&mut self, patience: Duration) -> Result<String, DeviceError> {
        let silence = match self.answers.recv_timeout(patience) {
            Ok(line) => return Ok(line),
            Err(RecvTimeoutError::Timeout) => ErrorKind::TimedOut,
            Err(RecvTimeoutError::Disconnected) => ErrorKind::BrokenPipe,
        };
        Err(DeviceError::Io(silence.into()))
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn lines_of(answers: impl Read + Send + 'static) -> Receiver<String> {
    let (said, heard) = channel();
    thread::spawn(move || {
        let mut answers = BufReader::new(answers);
        let mut line = Vec::new();
        while answers
            .read_until(b'\n', &mut line)
            .is_ok_and(|read| read > 0)
        {
            let whole = String::from_utf8_lossy(&line);
            if said
                .send(whole.trim_end_matches(['\r', '\n']).to_owned())
                .is_err()
            {
                return;
            }
            line.clear();
        }
    });
    heard
}
