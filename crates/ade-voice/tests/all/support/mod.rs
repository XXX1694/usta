use std::fs;
use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

pub struct Yard {
    pub home: tempfile::TempDir,
}

impl Yard {
    pub fn new() -> Self {
        Self {
            home: tempfile::tempdir().unwrap(),
        }
    }

    pub fn path(&self) -> &Path {
        self.home.path()
    }
}

pub fn pcm(path: &str) -> Vec<f32> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let bytes = fs::read(root.join(path)).unwrap();
    let mut decoder = flate2::read::GzDecoder::new(&bytes[..]);
    let mut raw = Vec::new();
    decoder.read_to_end(&mut raw).unwrap();
    raw.as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

pub struct Hub {
    pub url: String,
    pub seen: Arc<Mutex<Vec<String>>>,
    _worker: JoinHandle<()>,
}

impl Hub {
    pub fn serves(files: &[(&str, Vec<u8>)]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let files: Vec<(String, Vec<u8>)> = files
            .iter()
            .map(|(path, body)| ((*path).to_owned(), body.clone()))
            .collect();
        let worker = thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let line = req.lines().next().unwrap_or_default();
                let path = line.split_whitespace().nth(1).unwrap_or("/");
                log.lock().unwrap().push(path.to_owned());
                let body = files
                    .iter()
                    .find(|(name, _)| path.ends_with(name.as_str()))
                    .map(|(_, body)| body.as_slice())
                    .unwrap_or(b"");
                let status = if body.is_empty() {
                    "HTTP/1.1 404 Not Found\r\n"
                } else {
                    "HTTP/1.1 200 OK\r\n"
                };
                let head = format!(
                    "{status}Content-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(body);
            }
        });
        Self {
            url: format!("http://{addr}/"),
            seen,
            _worker: worker,
        }
    }

    pub fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }
}

pub fn models_home() -> Option<PathBuf> {
    std::env::var_os("USTA_VOICE_MODELS")
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .or_else(|| {
            let path = PathBuf::from("/tmp/tinyasr-models");
            path.is_dir().then_some(path)
        })
}
