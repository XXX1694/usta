use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io::{self, Read as _};
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use tokio::net::UnixStream;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::place::Place;

const READY_WITHIN: Duration = Duration::from_secs(5);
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
}

pub async fn reach(place: &Place, program: &Path) -> Result<UnixStream, StartError> {
    if let Ok(stream) = UnixStream::connect(&place.socket).await {
        return Ok(stream);
    }
    starts(place, program).await?;
    Ok(UnixStream::connect(&place.socket).await?)
}

fn log_of(place: &Place) -> io::Result<File> {
    let file = place.log();
    let is_long = file.metadata().is_ok_and(|log| log.len() > LONGEST_LOG);
    ade_core::disk::create_own_file(&file)?;
    let log = OpenOptions::new().append(true).open(&file)?;
    if is_long {
        log.set_len(0)?;
    }
    Ok(log)
}

fn store_of(place: &Place) -> Vec<&OsStr> {
    let store = place.store.as_ref();
    store.map_or_else(Vec::new, |store| {
        vec![OsStr::new("--store"), store.as_os_str()]
    })
}

async fn starts(place: &Place, program: &Path) -> Result<(), StartError> {
    place.is_made()?;
    let log = log_of(place)?;
    let mut command = Command::new(program);
    command
        .arg("run")
        .arg("--data")
        .arg(&place.data)
        .args(store_of(place))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(log);
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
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
