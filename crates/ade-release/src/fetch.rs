use std::fmt;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::thread;
use std::time::Duration;

use ade_core::disk;
use sha2::{Digest as _, Sha256};

use crate::fault::Fault;
use crate::offer::Offer;

const CURL: &str = "/usr/bin/curl";
const HOME: &str = "https://github.com/XXX1694/usta/releases/download/";
const AGENT: &str = "Usta";
const PART: &str = "part";
const WHOLE: &str = "dmg";
const LOOKS_EVERY: Duration = Duration::from_millis(50);
const HTTP_ERROR: i32 = 22;
const WRITE_ERROR: i32 = 23;
const CANNOT_GO_ON: i32 = 33;
const TOO_MUCH: i32 = 63;
const PAST_ITS_END: u16 = 416;
const LEAST_REFUSAL: u16 = 400;
const LONGEST_STATUS: u64 = 3;
const UNPACKED: u64 = 4;
const SPARE: u64 = 64 * 1024 * 1024;
const PIECE: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Web {
    pub home: String,
    pub speaks: &'static str,
}

impl Web {
    pub fn github() -> Self {
        Self {
            home: HOME.to_owned(),
            speaks: "=https",
        }
    }
}

type Allows = dyn Fn() -> bool + Send + Sync;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    Hash = 1,
    Image = 2,
    Copy = 3,
    Trial = 4,
}

#[derive(Default)]
pub struct Going {
    percent: AtomicU8,
    is_checking: AtomicBool,
    phase: AtomicU8,
    is_cancelled: AtomicBool,
    allows: Option<Box<Allows>>,
}

impl fmt::Debug for Going {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut told = to.debug_struct("Going");
        told.field("percent", &self.percent());
        told.field("is_checking", &self.is_checking());
        told.field("phase", &self.phase());
        told.finish_non_exhaustive()
    }
}

impl Going {
    pub fn only_while(allows: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self {
            allows: Some(Box::new(allows)),
            ..Self::default()
        }
    }

    pub fn may_load(&self) -> Result<(), Fault> {
        match self.allows.as_ref().is_none_or(|allows| allows()) {
            true => self.goes_on(),
            false => Err(Fault::Cancelled),
        }
    }

    pub fn percent(&self) -> u8 {
        self.percent.load(Ordering::Relaxed)
    }

    pub fn is_checking(&self) -> bool {
        self.is_checking.load(Ordering::Relaxed)
    }

    pub fn phase(&self) -> Option<Phase> {
        match self.phase.load(Ordering::Relaxed) {
            phase if phase == Phase::Hash as u8 => Some(Phase::Hash),
            phase if phase == Phase::Image as u8 => Some(Phase::Image),
            phase if phase == Phase::Copy as u8 => Some(Phase::Copy),
            phase if phase == Phase::Trial as u8 => Some(Phase::Trial),
            _ => None,
        }
    }

    pub fn shows(&self, phase: Phase) {
        self.is_checking.store(true, Ordering::Relaxed);
        self.phase.store(phase as u8, Ordering::Relaxed);
    }

    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }

    pub(crate) fn goes_on(&self) -> Result<(), Fault> {
        match self.is_cancelled() {
            true => Err(Fault::Cancelled),
            false => Ok(()),
        }
    }

    fn came(&self, bytes: u64, of: u64) {
        let percent = bytes.saturating_mul(100) / of.max(1);
        let percent = u8::try_from(percent.min(100)).unwrap_or(100);
        self.percent.store(percent, Ordering::Relaxed);
    }

    fn checks(&self) {
        self.shows(Phase::Hash);
    }
}

pub fn fetch(web: &Web, offer: &Offer, folder: &Path, going: &Going) -> Result<PathBuf, Fault> {
    let no_rights = |_| Fault::NoRights {
        folder: folder.to_owned(),
    };
    disk::create_own_folder(folder).map_err(no_rights)?;
    let whole = folder.join(&offer.sha256).with_extension(WHOLE);
    let part = whole.with_extension(PART);
    forget_all_but(folder, &[&whole, &part]);
    if whole.exists() {
        going.came(offer.size, offer.size);
        going.checks();
        if is_the_one(&whole, offer) {
            return Ok(whole);
        }
        fs::remove_file(&whole).map_err(no_rights)?;
        going.is_checking.store(false, Ordering::Relaxed);
    }
    has_room(offer, folder, length(&part))?;
    if length(&part) < offer.size {
        going.may_load()?;
        comes(web, offer, &part, going)?;
    }
    going.checks();
    if !is_the_one(&part, offer) {
        fs::remove_file(&part).map_err(no_rights)?;
        return Err(Fault::Damaged);
    }
    going.goes_on()?;
    fs::rename(&part, &whole).map_err(no_rights)?;
    Ok(whole)
}

pub fn is_whole(image: &Path) -> bool {
    let named = image.file_stem().and_then(|name| name.to_str());
    named.is_some_and(|named| hash_of(image).is_some_and(|hash| hash == named))
}

pub fn forget(folder: &Path) {
    forget_all_but(folder, &[]);
}

fn forget_all_but(folder: &Path, kept: &[&Path]) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        let is_ours = path.extension().is_some_and(|it| it == PART || it == WHOLE);
        if is_ours && !kept.contains(&path.as_path()) {
            fs::remove_file(&path).ok();
        }
    }
}

fn length(file: &Path) -> u64 {
    fs::symlink_metadata(file).map_or(0, |known| known.len())
}

fn has_room(offer: &Offer, folder: &Path, here: u64) -> Result<(), Fault> {
    let whole = offer.size.saturating_mul(1 + UNPACKED);
    let needs = whole.saturating_add(SPARE).saturating_sub(here);
    match disk::free_space(folder) {
        Some(free) if free < needs => Err(Fault::NoRoom {
            needs,
            folder: folder.to_owned(),
        }),
        _ => Ok(()),
    }
}

fn comes(web: &Web, offer: &Offer, part: &Path, going: &Going) -> Result<(), Fault> {
    let is_begun = length(part) > 0;
    let mut answer = asked(web, offer, part, going)?;
    if is_begun && answer.gives_no_rest() {
        fs::remove_file(part).ok();
        answer = asked(web, offer, part, going)?;
    }
    let here = length(part);
    match answer.code {
        Some(0) if here == offer.size => Ok(()),
        Some(TOO_MUCH) => Err(Fault::Damaged),
        Some(WRITE_ERROR) => {
            let folder = part.parent().unwrap_or(part);
            has_room(offer, folder, here)?;
            Err(Fault::NoRights {
                folder: folder.to_owned(),
            })
        }
        Some(HTTP_ERROR) if answer.status >= LEAST_REFUSAL => Err(Fault::Refused),
        Some(_) | None => {
            going.came(here, offer.size);
            Err(Fault::Stopped {
                at: going.percent().min(99),
            })
        }
    }
}

struct Answer {
    code: Option<i32>,
    status: u16,
}

impl Answer {
    fn gives_no_rest(&self) -> bool {
        self.code == Some(CANNOT_GO_ON) || self.status == PAST_ITS_END
    }
}

struct Asked(Child);

impl Asked {
    fn status(&mut self) -> u16 {
        let mut told = String::new();
        let said = self.0.stdout.take();
        let read = said.map(|said| said.take(LONGEST_STATUS).read_to_string(&mut told));
        match read {
            Some(Ok(_)) => told.trim().parse().unwrap_or(0),
            _ => 0,
        }
    }
}

impl Drop for Asked {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

fn asked(web: &Web, offer: &Offer, part: &Path, going: &Going) -> Result<Answer, Fault> {
    let mut command = Command::new(CURL);
    command
        .args(["-q", "-s", "-f", "-L", "--max-redirs", "5"])
        .args(["--proto", web.speaks, "--proto-redir", web.speaks])
        .args([
            "--connect-timeout",
            "20",
            "--speed-limit",
            "1",
            "--speed-time",
            "40",
        ])
        .args(["--max-filesize", &offer.size.to_string()])
        .args(["-w", "%{http_code}"])
        .args(["-A", AGENT, "--continue-at", "-", "-o"])
        .arg(part)
        .arg(format!("{}{}", web.home, offer.path()))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let child = ade_core::takes_nothing_along(&mut command).spawn();
    let mut child = Asked(child.map_err(|_| Fault::Tool { tool: "curl" })?);
    loop {
        going.may_load()?;
        going.came(length(part), offer.size);
        match child.0.try_wait() {
            Ok(None) => thread::sleep(LOOKS_EVERY),
            Ok(Some(ended)) => {
                return Ok(Answer {
                    code: ended.code(),
                    status: child.status(),
                });
            }
            Err(_) => {
                return Ok(Answer {
                    code: None,
                    status: 0,
                });
            }
        }
    }
}

fn is_the_one(file: &Path, offer: &Offer) -> bool {
    length(file) == offer.size && hash_of(file).is_some_and(|hash| hash == offer.sha256)
}

pub(crate) fn hash_of(file: &Path) -> Option<String> {
    let mut file = File::open(file).ok()?;
    let mut hash = Sha256::new();
    let mut piece = vec![0; PIECE];
    loop {
        match file.read(&mut piece).ok()? {
            0 => break,
            read => hash.update(piece.get(..read)?),
        }
    }
    let digits = hash.finalize();
    Some(digits.iter().map(|byte| format!("{byte:02x}")).collect())
}
