use std::thread;
use std::time::{Duration, Instant};

use super::link::Link;
use crate::error::DeviceError;
use crate::kept::Kept;

const DEX: &[u8] = include_bytes!("../../android-reader/reader.dex");
const MAIN: &str = "dev.usta.reader.Reader";
const STARTS_WITHIN: Duration = Duration::from_secs(6);
const READS_WITHIN: Duration = Duration::from_secs(12);
const TAKEN: &str = "already registered";
const TAKEN_FOR: Duration = Duration::from_millis(2_500);
const ASK_AGAIN: Duration = Duration::from_millis(150);
const SOMEBODY_ELSE: &str = "Another program reads the screen of this emulator now, for example an \
                             instrumented test. Android lets only one do that. Read it again when \
                             the other one is done.";
const WORDS: [&str; 2] = [" text=\"", " content-desc=\""];
const COMES_WITHIN: Duration = Duration::from_millis(1_500);
const LOOK_AGAIN: Duration = Duration::from_millis(50);
const MOST_LOSSES: u8 = 3;
const INSTEAD: &str = "Usta reads its screen with uiautomator, two seconds a time";

enum Way {
    Fast(Option<Kept>),
    Slow,
}

enum Said {
    Page(String),
    Lost(String),
    Unfit(String),
}

pub(super) struct Reader {
    way: Way,
    losses: u8,
    says_nothing: bool,
}

fn is_silent(page: &str) -> bool {
    !WORDS.iter().any(|words| page.contains(words))
}

fn heard(line: &str) -> Said {
    let (kind, rest) = line.split_once(' ').unwrap_or((line, ""));
    match (kind, rest.split_once(' ')) {
        ("page", Some((_, page))) => Said::Page(page.to_owned()),
        ("unfit", _) => Said::Unfit(rest.to_owned()),
        ("lost", _) => Said::Lost(rest.to_owned()),
        _ => Said::Lost("it answered in other words".to_owned()),
    }
}

fn script() -> String {
    let size = DEX.len();
    format!(
        "f=/data/local/tmp/usta-reader-$$.dex; head -c {size} > $f && \
         CLASSPATH=$f app_process /system/bin {MAIN}; rm -f $f"
    )
}

impl Reader {
    pub(super) fn wanted(fast: bool) -> Self {
        Self {
            way: if fast { Way::Fast(None) } else { Way::Slow },
            losses: 0,
            says_nothing: false,
        }
    }

    pub(super) fn page(&mut self, link: &Link) -> Result<Option<String>, DeviceError> {
        let mut silent_since = None;
        loop {
            let page = self.asked(link)?;
            let is_silent = page.as_deref().is_some_and(is_silent);
            let since: Instant = *silent_since.get_or_insert_with(Instant::now);
            if !is_silent || self.says_nothing || since.elapsed() >= COMES_WITHIN {
                self.says_nothing = is_silent;
                return Ok(page);
            }
            thread::sleep(LOOK_AGAIN);
        }
    }

    fn asked(&mut self, link: &Link) -> Result<Option<String>, DeviceError> {
        let mut taken_since = None;
        loop {
            let Way::Fast(kept) = &mut self.way else {
                return Ok(None);
            };
            match heard_from(kept, link) {
                Said::Page(page) => {
                    self.losses = 0;
                    return Ok(Some(page));
                }
                Said::Lost(why) if why.contains(TAKEN) => {
                    let since: Instant = *taken_since.get_or_insert_with(Instant::now);
                    if since.elapsed() > TAKEN_FOR {
                        return Err(DeviceError::Refused(SOMEBODY_ELSE.to_owned()));
                    }
                    thread::sleep(ASK_AGAIN);
                }
                Said::Unfit(why) => {
                    self.gives_up(link, &why);
                    return Ok(None);
                }
                Said::Lost(why) => {
                    self.loses(link, &why);
                    return Ok(None);
                }
            }
        }
    }

    fn loses(&mut self, link: &Link, why: &str) {
        self.losses += 1;
        if self.losses == MOST_LOSSES {
            self.gives_up(link, why);
            return;
        }
        tracing::debug!(why, "the fast reader of an emulator gave no page");
        self.way = Way::Fast(None);
    }

    fn gives_up(&mut self, link: &Link, why: &str) {
        tracing::info!(why, serial = link.serial(), "{INSTEAD}");
        self.way = Way::Slow;
    }
}

fn heard_from(kept: &mut Option<Kept>, link: &Link) -> Said {
    let answered = match kept {
        Some(reader) => question(reader),
        None => started(link).and_then(|(mut reader, hello)| {
            let first = match hello {
                Some(trouble) => Ok(trouble),
                None => question(&mut reader),
            };
            *kept = Some(reader);
            first
        }),
    };
    match answered {
        Ok(line) => heard(&line),
        Err(error) => {
            *kept = None;
            Said::Lost(error.to_string())
        }
    }
}

fn question(reader: &mut Kept) -> Result<String, DeviceError> {
    reader.tell(b"read\n")?;
    reader.answer(READS_WITHIN)
}

fn started(link: &Link) -> Result<(Kept, Option<String>), DeviceError> {
    let mut reader = link.kept(&["shell", &script()])?;
    reader.tell(DEX)?;
    let hello = reader.answer(STARTS_WITHIN)?;
    Ok((reader, Some(hello).filter(|hello| hello != "ready")))
}
