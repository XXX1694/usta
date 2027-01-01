use std::io::{BufRead, BufReader, Read};
use std::process::{Child, ChildStderr, ChildStdin, Stdio};
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ade_core::{Program, takes_nothing_along};

use super::keeper::Event;
use super::wire::{Asked, Told};
use crate::live::Feed;
use crate::parting::joined;

const THREAD: &str = "usta-iphone-pictures";
const LAST_WORDS: Duration = Duration::from_millis(1500);
const LOOK: Duration = Duration::from_millis(20);

pub(super) struct Helper {
    child: Child,
    asks: Option<ChildStdin>,
    reader: Option<JoinHandle<()>>,
}

impl Helper {
    pub(super) fn start(
        program: &Program,
        words: &[&str],
        run: u32,
        (feed, tell): (Feed, Sender<Event>),
    ) -> std::io::Result<Self> {
        let mut command = program.command(words);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = takes_nothing_along(&mut command).spawn()?;
        let last_words = child.stderr.take().map(overheard);
        let (asks, said) = (child.stdin.take(), child.stdout.take());
        let mut helper = Self {
            child,
            asks,
            reader: None,
        };
        let reader = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                let why = said.map(|said| listens(BufReader::new(said), run, &feed, &tell));
                let words = last_words.and_then(|words| joined(words, LAST_WORDS).flatten());
                let why = words.or(why).unwrap_or_default();
                let _ = tell.send(Event::Ended { run, why });
            })?;
        helper.reader = Some(reader);
        Ok(helper)
    }

    pub(super) fn ask(&mut self, asked: Asked) {
        let sent = self.asks.as_mut().map(|pipe| asked.write(pipe));
        if let Some(Err(error)) = sent {
            tracing::debug!(%error, "the helper of the iPhone hears nothing");
        }
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.asks = None;
        let deadline = Instant::now() + LAST_WORDS;
        while matches!(self.child.try_wait(), Ok(None)) {
            if Instant::now() >= deadline {
                let _ = self.child.kill();
                let _ = self.child.wait();
                break;
            }
            thread::sleep(LOOK);
        }
        if let Some(reader) = self.reader.take() {
            joined(reader, LAST_WORDS);
        }
    }
}

fn overheard(said: ChildStderr) -> JoinHandle<Option<String>> {
    thread::spawn(move || {
        let lines = BufReader::new(said).lines().map_while(Result::ok);
        lines.filter(|line| !line.trim().is_empty()).last()
    })
}

fn listens(mut said: impl Read, run: u32, feed: &Feed, tell: &Sender<Event>) -> String {
    loop {
        let told = match Told::read(&mut said) {
            Ok(Told::Shot(shot)) => match shot.picture() {
                Ok(picture) => {
                    feed.show(picture);
                    Event::Shown { run }
                }
                Err(error) => return error.to_string(),
            },
            Ok(told) => Event::Told { run, told },
            Err(error) => return error.to_string(),
        };
        if tell.send(told).is_err() {
            return String::new();
        }
    }
}
