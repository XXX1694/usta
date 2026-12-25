use std::ffi::CString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, ErrorKind, Read as _, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::thread;

const THREAD: &str = "usta-log-pipe";
const AT_ONCE: usize = 64 * 1024;
const FISH: &str = "fish";
const FOR_THE_OWNER: u32 = 0o700;
const TEE: &str = "/usr/bin/tee";

static MADE: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug)]
pub struct Pipe {
    path: PathBuf,
    is_gone: Arc<AtomicBool>,
}

fn quoted(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', r"'\''"))
}

impl Pipe {
    pub fn made_in(folder: &Path) -> io::Result<Self> {
        let mut builder = DirBuilder::new();
        builder.recursive(true).mode(FOR_THE_OWNER).create(folder)?;
        let number = MADE.fetch_add(1, SeqCst);
        let path = folder.join(format!("{}-{number}", std::process::id()));
        match fs::remove_file(&path) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let name = CString::new(path.as_os_str().as_bytes())?;
        if unsafe { libc::mkfifo(name.as_ptr(), libc::S_IRUSR | libc::S_IWUSR) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            path,
            is_gone: Arc::default(),
        })
    }

    pub fn line(&self, shell: &str, command: &str) -> String {
        let is_fish = Path::new(shell).ends_with(FISH);
        let (begins, ends) = match is_fish {
            true => ("begin;", "end"),
            false => ("{", "}"),
        };
        let place = quoted(&self.path);
        format!("[ -p {place} ] && {begins} {command}\n{ends} 2>&1 | {TEE} {place}")
    }

    pub(crate) fn reads(
        &self,
        mut heard: impl FnMut(Option<&[u8]>) + Send + 'static,
    ) -> io::Result<()> {
        let (path, is_gone) = (self.path.clone(), Arc::clone(&self.is_gone));
        thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                let mut buffer = vec![0; AT_ONCE];
                let mut pipe = File::open(path).ok();
                while let Some(open) = pipe.as_mut().filter(|_| !is_gone.load(SeqCst)) {
                    match open.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(count) => heard(Some(&buffer[..count])),
                        Err(error) if error.kind() == ErrorKind::Interrupted => {}
                        Err(_) => break,
                    }
                }
                drop(pipe);
                heard(None);
            })?;
        Ok(())
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        self.is_gone.store(true, SeqCst);
        let mut wakes = OpenOptions::new();
        wakes.write(true).custom_flags(libc::O_NONBLOCK);
        if let Ok(mut wakes) = wakes.open(&self.path) {
            let _ = wakes.write(b"\n");
        }
        let _ = fs::remove_file(&self.path);
    }
}
