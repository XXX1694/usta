use std::fs;
use std::io::{Cursor, ErrorKind, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::Program;
use image::{ImageFormat, Rgb, RgbImage};
use tempfile::TempDir;

use super::super::installed::{Dialect, Installed};
use super::super::{Decoder, Unreadable, over};
use super::STILL;
use super::script::script;
use super::stream::{Sent, spoken, written};
use crate::android::link::Link;
use crate::live::{Live, Memory, Picture};

const SERIAL: &str = "R58N12ABCDE";
const PATIENCE: Duration = Duration::from_secs(60);
const LOOK: Duration = Duration::from_millis(5);

const ADB: &str = r#"
room="$(dirname "$0")"
shift 2
printf '%s\n' "$*" | head -n 1 >> "$room/calls"
case "$1 $2" in
  "push "*) cp "$2" "$room/phone/${3##*/}" ;;
  "forward --remove") rm "$room/tunnels/${3#tcp:}" ;;
  "forward "*) port=$(cat "$room/port"); : > "$room/tunnels/$port"; echo "$port" ;;
  "exec-out screencap") cat "$room/still.png" ;;
  "shell wm") [ "$3" = size ] && echo "Physical size: 1080x2400" ;;
  "shell exec "*)
    does=$(printf '%s' "$2" | sed "s#/data/local/tmp#$room/phone#g")
    PATH="$room/bin:$PATH" ROOM="$room" sh -c "$does" ;;
  "shell rm") rm -f "$room/phone/${4##*/}" ;;
esac
exit 0
"#;

const SERVER: &str = r#"
printf '%s\n' "$CLASSPATH $*" > "$ROOM/args"
[ -f "$CLASSPATH" ] || exit 1
version=$(cat "$ROOM/version")
if [ "$3" != "$version" ]; then
  echo "[server] ERROR: The server version ($version) does not match the client ($3)" >&2
  exit 1
fi
if [ -f "$ROOM/broken" ]; then cat "$ROOM/broken" >&2; exit 1; fi
echo $$ > "$ROOM/server.new"
mv "$ROOM/server.new" "$ROOM/server"
exec sleep 600
"#;

pub(super) struct Phone {
    room: TempDir,
    dialect: Dialect,
    installed: Arc<Mutex<Option<Installed>>>,
    says: Sender<Option<Vec<u8>>>,
}

pub(super) fn until(what: &str, mut is_so: impl FnMut() -> bool) {
    let gives_up = Instant::now() + PATIENCE;
    while !is_so() {
        assert!(Instant::now() < gives_up, "{what} did not come");
        thread::sleep(LOOK);
    }
}

struct Painter;

impl Decoder for Painter {
    fn settings(&mut self, _: &[u8]) -> Result<(), Unreadable> {
        Ok(())
    }

    fn picture(&mut self, bytes: &[u8]) -> Result<Option<Picture>, Unreadable> {
        let [width, height, shade] = *bytes else {
            return Ok(None);
        };
        let stride = usize::from(width) * 4;
        let pixels = vec![shade; stride * usize::from(height)];
        let memory = Arc::new(Memory::holding(&pixels).unwrap());
        let size = (u32::from(width), u32::from(height));
        Ok(Picture::rgba(memory, size, stride).ok())
    }
}

fn runs(room: &Path) -> bool {
    let process = fs::read_to_string(room.join("server")).unwrap_or_default();
    let process = process.trim().parse().ok().filter(|process| *process > 1);
    process.is_some_and(|process: i32| unsafe { libc::kill(process, 0) == 0 })
}

fn is_hung_up(pictures: &TcpStream) -> bool {
    let looked = pictures
        .set_nonblocking(true)
        .and_then(|()| pictures.peek(&mut [0]));
    let _ = pictures.set_nonblocking(false);
    match looked {
        Ok(heard) => heard == 0,
        Err(error) => error.kind() != ErrorKind::WouldBlock,
    }
}

fn serves(listener: &TcpListener, room: &Path, heard: &Receiver<Option<Vec<u8>>>) {
    let mut kept: Option<Vec<u8>> = None;
    for knock in listener.incoming() {
        let Ok(mut pictures) = knock else { return };
        if !runs(room) || pictures.write_all(&[0]).is_err() {
            continue;
        }
        loop {
            let next = match kept.take() {
                Some(bytes) => Ok(Some(bytes)),
                None => heard.recv_timeout(LOOK),
            };
            if is_hung_up(&pictures) {
                kept = next.ok().flatten();
                break;
            }
            match next {
                Ok(Some(bytes)) => pictures.write_all(&bytes).unwrap(),
                Ok(None) => break,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

impl Phone {
    pub(super) fn with(version: &str, dialect: Dialect) -> Self {
        let room = tempfile::tempdir().unwrap();
        let at = |name: &str| room.path().join(name);
        for folder in ["phone", "tunnels", "bin"] {
            fs::create_dir_all(at(folder)).unwrap();
        }
        let still = RgbImage::from_pixel(STILL.0, STILL.1, Rgb([9, 90, 200]));
        let mut png = Cursor::new(Vec::new());
        still.write_to(&mut png, ImageFormat::Png).unwrap();
        fs::write(at("still.png"), png.into_inner()).unwrap();
        fs::write(at("version"), version).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        fs::write(
            at("port"),
            listener.local_addr().unwrap().port().to_string(),
        )
        .unwrap();
        script(&at("adb"), ADB);
        script(&at("bin/app_process"), SERVER);
        let (says, heard) = channel();
        let within = room.path().to_owned();
        thread::spawn(move || serves(&listener, &within, &heard));
        let phone = Self {
            room,
            dialect,
            installed: Arc::default(),
            says,
        };
        phone.named(version)
    }

    fn at(&self, name: &str) -> PathBuf {
        self.room.path().join(name)
    }

    pub(super) fn named(self, version: &str) -> Self {
        let server = self.at(&format!("scrcpy-server-v{version}"));
        fs::write(&server, "a server").unwrap();
        *self.installation() = Some(Installed {
            server,
            program: None,
        });
        self
    }

    fn installation(&self) -> MutexGuard<'_, Option<Installed>> {
        self.installed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn is_uninstalled(&self) {
        *self.installation() = None;
    }

    pub(super) fn is_installed(&self) {
        let server = self.at("scrcpy-server-v5.2");
        *self.installation() = Some(Installed {
            server,
            program: None,
        });
    }

    pub(super) fn breaks(&self, complaint: &str) {
        fs::write(self.at("broken"), complaint).unwrap();
    }

    pub(super) fn live(&self) -> Live {
        let link = Link::to_a_phone(&Program::at(self.at("adb")), SERIAL).unwrap();
        let installed = Arc::clone(&self.installed);
        let finds = move || {
            let installed = installed.lock().unwrap_or_else(PoisonError::into_inner);
            installed.clone()
        };
        over(&link, Some(|| Box::new(Painter)), Box::new(finds))
    }

    pub(super) fn opens(&self, sent: &[Sent<'_>]) {
        self.says(&spoken(self.dialect, sent));
    }

    pub(super) fn plays(&self, sent: &[Sent<'_>]) {
        let pieces = sent.iter().flat_map(|piece| written(self.dialect, *piece));
        self.says(&pieces.collect::<Vec<u8>>());
    }

    pub(super) fn says(&self, bytes: &[u8]) {
        self.says.send(Some(bytes.to_vec())).unwrap();
    }

    pub(super) fn hangs_up(&self) {
        self.says.send(None).unwrap();
    }

    fn calls(&self) -> Vec<String> {
        let calls = fs::read_to_string(self.at("calls")).unwrap_or_default();
        calls.lines().map(str::to_owned).collect()
    }

    pub(super) fn calls_of(&self, start: &str) -> usize {
        let calls = self.calls();
        calls.iter().filter(|call| call.starts_with(start)).count()
    }

    pub(super) fn has_called(&self, call: &str, times: usize) -> bool {
        self.calls_of(call) >= times
    }

    pub(super) fn server_args(&self) -> String {
        fs::read_to_string(self.at("args")).unwrap_or_default()
    }

    pub(super) fn server_runs(&self) -> bool {
        runs(self.room.path())
    }

    pub(super) fn tunnels(&self) -> usize {
        fs::read_dir(self.at("tunnels")).unwrap().count()
    }

    pub(super) fn jars(&self) -> usize {
        fs::read_dir(self.at("phone")).unwrap().count()
    }
}
