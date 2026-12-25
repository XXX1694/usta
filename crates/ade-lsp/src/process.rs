use std::collections::VecDeque;
use std::io::{self, BufRead as _, BufReader, ErrorKind, Read};
use std::path::Path;
use std::process::Child;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ade_core::Program;
use serde_json::Value;

use crate::client::{Client, Heard};

const LINES_KEPT: usize = 200;
const LONGEST_LINE: usize = 2_000;
const LAST_WORDS_TAKE: Duration = Duration::from_millis(300);
const TIME_TO_END: Duration = Duration::from_secs(5);
const LOOKS_EVERY: Duration = Duration::from_millis(20);

type Said = Arc<Mutex<VecDeque<String>>>;

pub(crate) struct Process {
    pub(crate) client: Client,
    child: Child,
    said: Said,
    keeps: JoinHandle<()>,
}

fn keeps(from: impl Read, said: &Said) {
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    while from.read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
        let mut words = String::from_utf8_lossy(&line).trim_end().to_owned();
        words.truncate(words.floor_char_boundary(LONGEST_LINE));
        line.clear();
        let mut said = said.lock().unwrap_or_else(PoisonError::into_inner);
        if said.len() == LINES_KEPT {
            said.pop_front();
        }
        said.push_back(words);
    }
}

fn ends_the_group(leader: u32, signal: i32) {
    if let Ok(leader) = i32::try_from(leader)
        && leader > 1
    {
        unsafe {
            libc::killpg(leader, signal);
        }
    }
}

impl Process {
    pub(crate) fn start(
        program: &Program,
        root: &Path,
        args: &[&str],
        answers: impl Fn(&str, &Value) -> Option<Value> + Send + 'static,
        hears: impl Fn(Heard) + Send + 'static,
    ) -> io::Result<Self> {
        let mut child = program.clone().in_folder(root).talked_to(args)?;
        let (Some(into), Some(from), Some(errors)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(ErrorKind::BrokenPipe.into());
        };
        let said = Said::default();
        let keeping = Arc::clone(&said);
        let keeps = thread::spawn(move || keeps(errors, &keeping));
        Ok(Self {
            client: Client::over(from, into, answers, hears),
            child,
            said,
            keeps,
        })
    }

    pub(crate) fn last_words(mut self) -> Vec<String> {
        self.is_dropped();
        let until = Instant::now() + LAST_WORDS_TAKE;
        while !self.keeps.is_finished() && Instant::now() < until {
            thread::sleep(LOOKS_EVERY);
        }
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        said.iter().cloned().collect()
    }

    fn has_ended_within(&mut self, time: Duration) -> bool {
        let until = Instant::now() + time;
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) | Err(_) => return true,
                Ok(None) if Instant::now() >= until => return false,
                Ok(None) => thread::sleep(LOOKS_EVERY),
            }
        }
    }

    pub(crate) fn ends(mut self) {
        let client = self.client.clone();
        client.ask_and_heed("shutdown", &Value::Null, {
            let client = client.clone();
            move |_| {
                client.tell("exit", &Value::Null);
                client.hangs_up();
            }
        });
        if !self.has_ended_within(TIME_TO_END) {
            ends_the_group(self.child.id(), libc::SIGTERM);
            self.has_ended_within(TIME_TO_END / 5);
        }
        self.is_dropped();
    }

    fn is_dropped(&mut self) {
        ends_the_group(self.child.id(), libc::SIGKILL);
        self.child.wait().ok();
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            self.is_dropped();
        }
    }
}
