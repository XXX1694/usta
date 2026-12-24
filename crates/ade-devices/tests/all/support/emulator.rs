use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use bytes::{BufMut, Bytes, BytesMut};
use h2::RecvStream;
use h2::server::{self, SendResponse};
use http::{HeaderMap, Request, Response};
use tempfile::TempDir;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use super::proto::{bytes, fields, number, spoken, words};

pub const TOKEN: &str = "c2VjcmV0LXRva2Vu==";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub size: (u32, u32),
    pub rotation: u64,
    pub shade: u8,
}

#[derive(Default)]
pub struct Notes {
    pub calls: Vec<String>,
    pub events: Vec<String>,
    pub clipboard: String,
    pub angles: Vec<u8>,
    pub at_once: bool,
    pub asked_for: Vec<(u64, u64)>,
    pub files: Vec<PathBuf>,
    pub watching: usize,
    pub connected: usize,
    pub turned_away: usize,
}

struct Shared {
    notes: Mutex<Notes>,
    shown: watch::Sender<Shown>,
    severed: watch::Sender<u32>,
    asleep: watch::Sender<bool>,
    up_for_ms: u64,
    refuses: Option<&'static str>,
}

pub struct Emulator {
    pub port: u16,
    pub discovery: PathBuf,
    shared: Arc<Shared>,
    process: Child,
    _registry: TempDir,
}

impl Emulator {
    pub fn start() -> Emulator {
        Emulator::up_for(600_000, None)
    }

    pub fn just_booted() -> Emulator {
        Emulator::up_for(1, None)
    }

    pub fn refusing(status: &'static str) -> Emulator {
        Emulator::up_for(600_000, Some(status))
    }

    fn up_for(up_for_ms: u64, refuses: Option<&'static str>) -> Emulator {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let shown = Shown {
            size: (128, 256),
            rotation: 0,
            shade: 1,
        };
        let shared = Arc::new(Shared {
            notes: Mutex::default(),
            shown: watch::channel(shown).0,
            severed: watch::channel(0).0,
            asleep: watch::channel(false).0,
            up_for_ms,
            refuses,
        });
        let serving = Arc::clone(&shared);
        thread::spawn(move || serve(listener, &serving));
        let process = Command::new("/bin/sleep").arg("600").spawn().unwrap();
        let registry = tempfile::tempdir().unwrap();
        let discovery = described_in(registry.path(), process.id(), port, TOKEN);
        Emulator {
            port,
            discovery,
            shared,
            process,
            _registry: registry,
        }
    }

    pub fn sleeps(&self, is_asleep: bool) {
        self.shared.asleep.send_replace(is_asleep);
    }

    pub fn show(&self, shown: Shown) {
        self.shared.shown.send_replace(shown);
    }

    pub fn sever(&self) {
        self.shared.severed.send_modify(|times| *times += 1);
    }

    pub fn die(&mut self) {
        self.process.kill().unwrap();
        self.process.wait().unwrap();
        self.sever();
    }

    pub fn notes<T>(&self, read: impl FnOnce(&mut Notes) -> T) -> T {
        read(&mut self.shared.notes.lock().unwrap())
    }

    pub fn events_once(&self, wanted: usize) -> Vec<String> {
        until("the events", || {
            self.notes(|notes| notes.events.len() >= wanted)
        });
        self.notes(|notes| notes.events.clone())
    }
}

impl Drop for Emulator {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        self.sever();
    }
}

pub fn described_in(registry: &Path, process: u32, port: u16, token: &str) -> PathBuf {
    let file = registry.join(format!("pid_{process}.ini"));
    let text = format!("port.serial=5554\ngrpc.port={port}\ngrpc.token={token}\n");
    fs::write(&file, text).unwrap();
    file
}

pub fn until(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

fn serve(listener: std::net::TcpListener, shared: &Arc<Shared>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let listener = TcpListener::from_std(listener).unwrap();
        while let Ok((socket, _)) = listener.accept().await {
            let shared = Arc::clone(shared);
            tokio::spawn(async move {
                let mut severed = shared.severed.subscribe();
                shared.notes.lock().unwrap().connected += 1;
                tokio::select! {
                    () = talk(socket, &shared) => {}
                    _ = severed.changed() => {}
                }
                shared.notes.lock().unwrap().connected -= 1;
            });
        }
    });
}

async fn talk(socket: TcpStream, shared: &Arc<Shared>) {
    let Ok(mut connection) = server::handshake(socket).await else {
        return;
    };
    let mut answering = tokio::task::JoinSet::new();
    while let Some(Ok((request, respond))) = connection.accept().await {
        let shared = Arc::clone(shared);
        answering.spawn(async move { answer(request, respond, &shared).await });
    }
}

async fn answer(
    request: Request<RecvStream>,
    mut respond: SendResponse<Bytes>,
    shared: &Shared,
) -> Option<()> {
    let method = request.uri().path().rsplit('/').next()?.to_owned();
    let pass = request.headers().get("authorization").cloned();
    let let_in = pass.is_some_and(|pass| pass == format!("Bearer {TOKEN}").as_str());
    let refusal = if let_in { shared.refuses } else { Some("16") };
    let mut asleep = shared.asleep.subscribe();
    asleep.wait_for(|is_asleep| !is_asleep).await.ok()?;
    if let Some(status) = refusal {
        shared.notes.lock().unwrap().turned_away += 1;
        let refused = Response::builder()
            .header("grpc-status", status)
            .header("grpc-message", "no")
            .body(())
            .ok()?;
        respond.send_response(refused, true).ok()?;
        return None;
    }
    shared.notes.lock().unwrap().calls.push(method.clone());
    let mut asked = request.into_body();
    if method == "streamInputEvent" {
        listen(&mut asked, shared).await;
        return None;
    }
    let message = next_message(&mut asked, &mut BytesMut::new()).await?;
    let mut body = respond.send_response(Response::new(()), false).ok()?;
    if method == "streamScreenshot" {
        shared.notes.lock().unwrap().watching += 1;
        let watched = Watched(shared);
        pictures(&message, &mut body, watched.0).await;
        return None;
    }
    let said = simple(&method, &message, shared);
    body.send_data(framed(&said), false).ok()?;
    let mut trailers = HeaderMap::new();
    trailers.insert("grpc-status", "0".parse().ok()?);
    body.send_trailers(trailers).ok()
}

struct Watched<'a>(&'a Shared);

impl Drop for Watched<'_> {
    fn drop(&mut self) {
        self.0.notes.lock().unwrap().watching -= 1;
    }
}

fn simple(method: &str, message: &[u8], shared: &Shared) -> Vec<u8> {
    let mut notes = shared.notes.lock().unwrap();
    let mut said = Vec::new();
    match method {
        "getStatus" => {
            bytes(&mut said, 1, b"a stand-in");
            number(&mut said, 2, shared.up_for_ms);
        }
        "getClipboard" => bytes(&mut said, 1, notes.clipboard.as_bytes()),
        "setClipboard" => notes.clipboard = words(message, 1),
        "getPhysicalModel" => bytes(&mut said, 3, &notes.angles),
        "setPhysicalModel" => {
            for (field, value, inner) in fields(message) {
                match field {
                    3 => notes.angles = inner.to_vec(),
                    4 => notes.at_once = value == 1,
                    _ => {}
                }
            }
        }
        _ => {}
    }
    said
}

async fn listen(asked: &mut RecvStream, shared: &Shared) {
    let mut gathered = BytesMut::new();
    while let Some(event) = next_message(asked, &mut gathered).await {
        shared.notes.lock().unwrap().events.push(spoken(&event));
    }
}

async fn pictures(wanted: &[u8], body: &mut h2::SendStream<Bytes>, shared: &Shared) {
    let (mut most, mut file) = ((0, 0), None);
    for (field, value, inner) in fields(wanted) {
        match field {
            3 => most.0 = value,
            4 => most.1 = value,
            6 => file = words(inner, 2).strip_prefix("file://").map(PathBuf::from),
            _ => {}
        }
    }
    let path = file.expect("a file for the pictures");
    let file = OpenOptions::new()
        .write(true)
        .open(&path)
        .expect("the file");
    {
        let mut notes = shared.notes.lock().unwrap();
        notes.asked_for.push(most);
        notes.files.push(path);
    }
    let mut shown = shared.shown.subscribe();
    loop {
        let now = scaled(*shown.borrow_and_update(), most);
        if body.send_data(framed(&painted(&file, now)), false).is_err() {
            return;
        }
        tokio::select! {
            changed = shown.changed() => if changed.is_err() { return },
            _ = std::future::poll_fn(|context| body.poll_reset(context)) => return,
        }
    }
}

fn scaled(shown: Shown, most: (u64, u64)) -> Shown {
    let (width, height) = (u64::from(shown.size.0), u64::from(shown.size.1));
    if most.0 == 0 || (width <= most.0 && height <= most.1) {
        return shown;
    }
    let (width, height) = if width * most.1 > height * most.0 {
        (most.0, height * most.0 / width)
    } else {
        (width * most.1 / height, most.1)
    };
    Shown {
        size: (width as u32, height as u32),
        ..shown
    }
}

fn painted(file: &File, shown: Shown) -> Vec<u8> {
    let (width, height) = shown.size;
    let pixels = vec![shown.shade; width as usize * height as usize * 4];
    file.write_all_at(&pixels, 0).expect("the pixels");
    let mut rotation = Vec::new();
    number(&mut rotation, 1, shown.rotation);
    let mut format = Vec::new();
    number(&mut format, 1, 1);
    bytes(&mut format, 2, &rotation);
    number(&mut format, 3, width.into());
    number(&mut format, 4, height.into());
    let mut image = Vec::new();
    bytes(&mut image, 1, &format);
    image
}

fn framed(message: &[u8]) -> Bytes {
    let mut framed = BytesMut::new();
    framed.put_u8(0);
    framed.put_u32(message.len() as u32);
    framed.put_slice(message);
    framed.freeze()
}

async fn next_message(body: &mut RecvStream, gathered: &mut BytesMut) -> Option<Bytes> {
    loop {
        if let Some(prefix) = gathered.first_chunk::<5>() {
            let length = u32::from_be_bytes([prefix[1], prefix[2], prefix[3], prefix[4]]) as usize;
            if gathered.len() >= 5 + length {
                return Some(gathered.split_to(5 + length).freeze().slice(5..));
            }
        }
        let chunk = body.data().await?.ok()?;
        body.flow_control().release_capacity(chunk.len()).ok()?;
        gathered.extend_from_slice(&chunk);
    }
}
