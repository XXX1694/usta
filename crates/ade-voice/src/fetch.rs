use std::fs::{self, File};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::thread;
use std::time::Duration;

use ade_core::disk;
use flate2::read::GzDecoder;
use sha2::{Digest as _, Sha256};
use thiserror::Error;

use crate::pack::{Pack, Part, WEIGHTS_REV};

const CURL: &str = "/usr/bin/curl";
const HOME: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/";
const AGENT: &str = "Usta";
const PART: &str = "part";
const LOOKS_EVERY: Duration = Duration::from_millis(50);
const CANNOT_PROXY: i32 = 5;
const CANNOT_RESOLVE: i32 = 6;
const CANNOT_CONNECT: i32 = 7;
const HTTP_ERROR: i32 = 22;
const WRITE_ERROR: i32 = 23;
const TIMED_OUT: i32 = 28;
const CANNOT_GO_ON: i32 = 33;
const SSL_FAILED: i32 = 35;
const GOT_NOTHING: i32 = 52;
const RECV_FAILED: i32 = 56;
const TOO_MUCH: i32 = 63;
const PIECE: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Web {
    pub home: String,
    pub rev: String,
    pub speaks: &'static str,
}

impl Web {
    pub fn huggingface() -> Self {
        Self {
            home: HOME.to_owned(),
            rev: WEIGHTS_REV.to_owned(),
            speaks: "=https",
        }
    }

    pub fn at(home: impl Into<String>, rev: impl Into<String>) -> Self {
        Self {
            home: home.into(),
            rev: rev.into(),
            speaks: "=https",
        }
    }

    fn url(&self, remote: &str) -> String {
        format!(
            "{}/{}/{}",
            self.home.trim_end_matches('/'),
            self.rev,
            remote
        )
    }

    pub fn allows(&self, url: &str) -> bool {
        let prefix = format!("{}/{}/models/", self.home.trim_end_matches('/'), self.rev);
        url.starts_with(&prefix) && !url.contains("..")
    }
}

#[derive(Default)]
pub struct Going {
    percent: AtomicU8,
    is_cancelled: AtomicBool,
}

impl Going {
    pub fn percent(&self) -> u8 {
        self.percent.load(Ordering::Relaxed)
    }

    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    pub fn done(&self) {
        self.percent.store(100, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }

    fn goes_on(&self) -> Result<(), FetchFail> {
        match self.is_cancelled() {
            true => Err(FetchFail::Cancelled),
            false => Ok(()),
        }
    }

    fn came(&self, bytes: u64, of: u64) {
        let percent = bytes.saturating_mul(100) / of.max(1);
        let percent = u8::try_from(percent.min(100)).unwrap_or(100);
        self.percent.store(percent, Ordering::Relaxed);
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FetchFail {
    #[error("the download was called off")]
    Cancelled,
    #[error("no network to download the voice pack")]
    Offline,
    #[error("the download stopped at {at}%")]
    Stopped { at: u8 },
    #[error("the downloaded voice pack is damaged")]
    Damaged,
    #[error("cannot write the voice pack in {folder}: {detail}")]
    NoRights { folder: PathBuf, detail: String },
    #[error("curl is missing")]
    Tool,
}

pub fn bring(web: &Web, packs: &[Pack], home: &Path, going: &Going) -> Result<(), FetchFail> {
    let whole: u64 = packs.iter().map(|pack| pack.bytes()).sum();
    let mut done = 0_u64;
    for pack in packs {
        let folder = pack.folder(home);
        let no_rights = |error: std::io::Error| FetchFail::NoRights {
            folder: folder.clone(),
            detail: error.to_string(),
        };
        disk::create_own_folder(&folder).map_err(no_rights)?;
        for part in pack.parts() {
            bring_part(web, &folder, part, going, done, whole)?;
            done = done.saturating_add(part.bytes);
            going.came(done, whole);
        }
        going.goes_on()?;
        fs::write(pack.mark(home), WEIGHTS_REV.as_bytes()).map_err(no_rights)?;
    }
    going.done();
    Ok(())
}

fn bring_part(
    web: &Web,
    folder: &Path,
    part: Part,
    going: &Going,
    before: u64,
    whole: u64,
) -> Result<(), FetchFail> {
    let local = folder.join(part.local);
    if local.is_file() {
        return Ok(());
    }
    let gz = folder.join(part.gz_name());
    let part_file = gz.with_extension(PART);
    if !(gz.is_file() && is_the_one(&gz, part)) {
        download(web, part, &part_file, going, before, whole)?;
        going.goes_on()?;
        if !is_the_one(&part_file, part) {
            fs::remove_file(&part_file).ok();
            return Err(FetchFail::Damaged);
        }
        fs::rename(&part_file, &gz).map_err(|error| FetchFail::NoRights {
            folder: folder.to_owned(),
            detail: error.to_string(),
        })?;
    }
    unpack(&gz, &local, folder)?;
    fs::remove_file(&gz).ok();
    Ok(())
}

fn download(
    web: &Web,
    part: Part,
    into: &Path,
    going: &Going,
    before: u64,
    whole: u64,
) -> Result<(), FetchFail> {
    let url = web.url(part.remote);
    if !web.allows(&url) {
        return Err(FetchFail::Damaged);
    }
    let is_begun = length(into) > 0;
    let code = asked(web, &url, into, going, before, whole, part.bytes)?;
    let code = match code {
        Some(CANNOT_GO_ON) if is_begun => {
            fs::remove_file(into).ok();
            asked(web, &url, into, going, before, whole, part.bytes)?
        }
        code => code,
    };
    let here = length(into);
    match code {
        Some(0) if here == part.bytes => Ok(()),
        Some(HTTP_ERROR | CANNOT_GO_ON) if here == part.bytes => Ok(()),
        Some(TOO_MUCH) => {
            fs::remove_file(into).ok();
            Err(FetchFail::Damaged)
        }
        Some(WRITE_ERROR) => Err(FetchFail::NoRights {
            folder: into.parent().unwrap_or(into).to_owned(),
            detail: "io".into(),
        }),
        Some(
            CANNOT_PROXY | CANNOT_RESOLVE | CANNOT_CONNECT | HTTP_ERROR | TIMED_OUT | SSL_FAILED
            | GOT_NOTHING | RECV_FAILED,
        ) => Err(FetchFail::Offline),
        Some(_) | None => {
            going.came(before.saturating_add(here), whole);
            if going.is_cancelled() {
                Err(FetchFail::Cancelled)
            } else {
                Err(FetchFail::Stopped {
                    at: going.percent().min(99),
                })
            }
        }
    }
}

struct Asked(Child);

impl Drop for Asked {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

fn asked(
    web: &Web,
    url: &str,
    into: &Path,
    going: &Going,
    before: u64,
    whole: u64,
    size: u64,
) -> Result<Option<i32>, FetchFail> {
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
        .args(["--max-filesize", &size.to_string()])
        .args(["-A", AGENT, "--continue-at", "-", "-o"])
        .arg(into)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child = ade_core::takes_nothing_along(&mut command).spawn();
    let mut child = Asked(child.map_err(|_| FetchFail::Tool)?);
    loop {
        going.goes_on()?;
        going.came(before.saturating_add(length(into)), whole);
        match child.0.try_wait() {
            Ok(None) => thread::sleep(LOOKS_EVERY),
            Ok(Some(status)) => return Ok(status.code()),
            Err(_) => return Ok(None),
        }
    }
}

fn unpack(gz: &Path, into: &Path, folder: &Path) -> Result<(), FetchFail> {
    let staging = into.with_extension("tmp");
    let file = File::open(gz).map_err(|error| FetchFail::NoRights {
        folder: folder.to_owned(),
        detail: error.to_string(),
    })?;
    let mut decoder = GzDecoder::new(file);
    let written = (|| {
        let mut out = File::create(&staging).map_err(|error| FetchFail::NoRights {
            folder: folder.to_owned(),
            detail: error.to_string(),
        })?;
        let mut piece = vec![0; PIECE];
        loop {
            let read = decoder.read(&mut piece).map_err(|_| FetchFail::Damaged)?;
            if read == 0 {
                break;
            }
            out.write_all(&piece[..read])
                .map_err(|error| FetchFail::NoRights {
                    folder: folder.to_owned(),
                    detail: error.to_string(),
                })?;
        }
        Ok(())
    })();
    if written.is_err() {
        fs::remove_file(&staging).ok();
        return written;
    }
    fs::rename(&staging, into).map_err(|error| {
        fs::remove_file(&staging).ok();
        FetchFail::NoRights {
            folder: folder.to_owned(),
            detail: error.to_string(),
        }
    })?;
    Ok(())
}

fn length(file: &Path) -> u64 {
    fs::symlink_metadata(file).map_or(0, |known| known.len())
}

fn is_the_one(file: &Path, part: Part) -> bool {
    length(file) == part.bytes && hash_of(file).is_some_and(|hash| hash == part.sha256)
}

fn hash_of(file: &Path) -> Option<String> {
    let mut file = File::open(file).ok()?;
    let mut hash = Sha256::new();
    let mut piece = vec![0; PIECE];
    loop {
        let read = file.read(&mut piece).ok()?;
        if read == 0 {
            break;
        }
        hash.update(&piece[..read]);
    }
    let digits = hash.finalize();
    Some(digits.iter().map(|byte| format!("{byte:02x}")).collect())
}
