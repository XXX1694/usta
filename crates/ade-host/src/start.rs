use std::env;
use std::ffi::{OsStr, OsString};
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use tokio::net::UnixStream;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::files::own_file;
use crate::greeting::{greets, is_the_host_behind};
use crate::lock::WAITS_FOR_ANOTHER;
use crate::place::Place;
use crate::wire::{Hello, Welcome};

const READY_WITHIN: Duration = WAITS_FOR_ANOTHER.saturating_add(Duration::from_secs(2));
const HANDED_OVER: [&str; 11] = [
    "HOME",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "LOGNAME",
    "PATH",
    "SHELL",
    "TMPDIR",
    "USER",
    "__CF_USER_TEXT_ENCODING",
    "RUST_BACKTRACE",
];
const TRIES: usize = 3;
const LONGEST_LOG: u64 = 1024 * 1024;
pub const READY: u8 = b'+';

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("the host did not start: {0}")]
    Io(#[from] io::Error),
    #[error("the host did not say within {} s that it is ready", READY_WITHIN.as_secs())]
    Silent,
    #[error("the host ended before it was ready")]
    Ended,
    #[error("another program stands behind the door of the host")]
    Stranger,
    #[error("the host does not let this window in: {0}")]
    Refused(String),
}

pub async fn reach(place: &Place, program: &Path) -> Result<UnixStream, StartError> {
    for _ in 0..TRIES {
        if let Ok(stream) = UnixStream::connect(&place.socket).await
            && is_the_host_behind(&stream, Some(program)).await
        {
            return Ok(stream);
        }
        starts(place, program).await?;
    }
    Err(StartError::Stranger)
}

pub async fn enter(
    place: &Place,
    program: &Path,
    hello: Hello,
) -> Result<(UnixStream, Welcome), StartError> {
    let mut stream = reach(place, program).await?;
    let welcome = greets(&mut stream, Some(program), hello).await?;
    Ok((stream, welcome))
}

fn store_of(place: &Place) -> Vec<&OsStr> {
    let store = place.store.as_ref();
    store.map_or_else(Vec::new, |store| {
        vec![OsStr::new("--store"), store.as_os_str()]
    })
}

fn handed_over() -> impl Iterator<Item = (&'static str, OsString)> {
    let all = HANDED_OVER.into_iter();
    all.filter_map(|name| Some((name, env::var_os(name)?)))
}

fn stands_alone(command: &mut Command) {
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

pub(crate) fn sends_who_stops_it(place: &Place, program: &Path) -> io::Result<()> {
    let mut command = Command::new(program);
    command
        .args([OsStr::new("stop"), OsStr::new("--data")])
        .arg(&place.data)
        .env_clear()
        .envs(handed_over())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    stands_alone(&mut command);
    let mut child = ade_core::takes_nothing_along(&mut command).spawn()?;
    thread::Builder::new()
        .name("usta-host-stop".to_owned())
        .spawn(move || child.wait())?;
    Ok(())
}

async fn starts(place: &Place, program: &Path) -> Result<(), StartError> {
    place.is_made()?;
    let mut log = own_file(&place.log())?;
    match log.metadata()?.len() > LONGEST_LOG {
        true => log.set_len(0)?,
        false => drop(log.seek(SeekFrom::End(0))?),
    }
    let mut command = Command::new(program);
    command
        .arg("run")
        .arg("--data")
        .arg(&place.data)
        .args(store_of(place))
        .args(
            place
                .journal
                .iter()
                .flat_map(|folder| [OsStr::new("--journal"), folder.as_os_str()]),
        )
        .env_clear()
        .envs(handed_over())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(log);
    stands_alone(&mut command);
    let mut child = ade_core::takes_nothing_along(&mut command).spawn()?;
    let mut says = child.stdout.take().ok_or(StartError::Ended)?;
    let (tell, told) = oneshot::channel();
    thread::Builder::new()
        .name("usta-host-start".to_owned())
        .spawn(move || {
            let mut word = [0];
            let is_ready = says.read_exact(&mut word).is_ok() && word == [READY];
            let _ = tell.send(is_ready);
            let _ = child.wait();
        })?;
    match timeout(READY_WITHIN, told).await {
        Ok(Ok(true)) => Ok(()),
        Ok(_) => Err(StartError::Ended),
        Err(_) => Err(StartError::Silent),
    }
}
