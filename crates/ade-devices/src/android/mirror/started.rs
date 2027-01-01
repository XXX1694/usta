use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::io::{ErrorKind, Read};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use super::installed::Version;
use crate::android::link::Link;
use crate::android::{QUICK, SLOW};
use crate::error::DeviceError;
use crate::kept::Kept;

const FOLDER: &str = "/data/local/tmp";
const MAIN: &str = "com.genymobile.scrcpy.Server";
const SOCKET: &str = "scrcpy_";
const OPTIONS: &str = "log_level=warn tunnel_forward=true audio=false control=false \
                       cleanup=false power_on=false video_codec=h264 max_fps=60 \
                       send_device_meta=false";
const CONNECTS_WITHIN: Duration = Duration::from_secs(10);
const KNOCKS_FOR: Duration = Duration::from_secs(3);
const KNOCKS_AGAIN: Duration = Duration::from_millis(50);
const THIRTY_ONE_BITS: u64 = 0x7fff_ffff;

pub(super) struct Running {
    pub(super) pictures: TcpStream,
    _server: Kept,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Trouble {
    #[error("nobody looks any more")]
    Unwanted,
    #[error("the server is of the version {0}")]
    OtherVersion(Version),
    #[error("the server ended: {0}")]
    Ended(String),
    #[error("the server did not answer: {0}")]
    Silent(String),
    #[error(transparent)]
    Device(#[from] DeviceError),
}

struct Tunnel<'a> {
    link: &'a Link,
    port: u16,
}

impl<'a> Tunnel<'a> {
    fn to(link: &'a Link, name: &str) -> Result<Self, DeviceError> {
        let remote = format!("localabstract:{SOCKET}{name}");
        let said = link.text(&["forward", "tcp:0", &remote], QUICK)?;
        let port = said.trim().parse().map_err(|_| {
            DeviceError::Parse(format!("adb forward gave no port: {}", said.trim()))
        })?;
        Ok(Self { link, port })
    }

    fn knocks(&self) -> Option<TcpStream> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let mut pictures = TcpStream::connect_timeout(&address, KNOCKS_FOR).ok()?;
        pictures.set_read_timeout(Some(KNOCKS_FOR)).ok()?;
        pictures.read_exact(&mut [0]).ok()?;
        pictures.set_read_timeout(None).ok()?;
        Some(pictures)
    }
}

impl Drop for Tunnel<'_> {
    fn drop(&mut self) {
        let port = format!("tcp:{}", self.port);
        if let Err(error) = self.link.text(&["forward", "--remove", &port], QUICK) {
            tracing::debug!(%error, "a tunnel to a phone was gone already");
        }
    }
}

fn a_name() -> String {
    format!(
        "{:08x}",
        RandomState::new().hash_one(Instant::now()) & THIRTY_ONE_BITS
    )
}

fn script(jar: &str, name: &str, version: &Version) -> String {
    format!(
        "exec 3<&0\n\
         CLASSPATH={jar} app_process / {MAIN} {version} scid={name} {OPTIONS} \
         </dev/null 2>&1 3<&- &\n\
         server=$!\n\
         trap 'kill $server' HUP TERM\n\
         (trap '' HUP; read -r line <&3; kill $server) >/dev/null 2>&1 &\n\
         ear=$!\n\
         exec 3<&-\n\
         wait $server\n\
         kill $ear 2>/dev/null\n\
         rm -f {jar}"
    )
}

pub(super) fn started(
    link: &Link,
    server: &Path,
    version: &Version,
    is_unwanted: &dyn Fn() -> bool,
) -> Result<Running, Trouble> {
    let name = a_name();
    let jar = format!("{FOLDER}/usta-scrcpy-{name}.jar");
    let tunnel = Tunnel::to(link, &name)?;
    let server = server.to_string_lossy();
    let running = link
        .text(&["push", &server, &jar], SLOW)
        .and_then(|_| link.kept(&["shell", &script(&jar, &name, version)]));
    let mut running = running.inspect_err(|_| {
        let _ = link.shell(&["rm", "-f", &jar], QUICK);
    })?;
    let pictures = connected(&tunnel, &mut running, is_unwanted)?;
    Ok(Running {
        pictures,
        _server: running,
    })
}

fn connected(
    tunnel: &Tunnel<'_>,
    server: &mut Kept,
    is_unwanted: &dyn Fn() -> bool,
) -> Result<TcpStream, Trouble> {
    let gives_up = Instant::now() + CONNECTS_WITHIN;
    let mut said = String::new();
    loop {
        if is_unwanted() {
            return Err(Trouble::Unwanted);
        }
        if let Some(pictures) = tunnel.knocks() {
            return Ok(pictures);
        }
        match server.answer(KNOCKS_AGAIN) {
            Ok(line) => {
                if let Some(version) = Version::wanted_by(&line) {
                    return Err(Trouble::OtherVersion(version));
                }
                said.push_str(&line);
                said.push('\n');
            }
            Err(DeviceError::Io(error)) if error.kind() == ErrorKind::TimedOut => {}
            Err(_) => return Err(Trouble::Ended(said)),
        }
        if Instant::now() >= gives_up {
            return Err(Trouble::Silent(said));
        }
    }
}
