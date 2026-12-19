use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub const SCRIPT_NAME: &str = "usta-hook";
pub const SESSION_VARIABLE: &str = "USTA_SESSION";
pub const SESSION_HEADER: &str = "x-usta-session";
const ASK_SECONDS: u32 = 3_600;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forwarder {
    pub script: PathBuf,
    pub endpoint: PathBuf,
}

impl Forwarder {
    pub fn at(home: &Path) -> Self {
        Self {
            script: home.join("bin").join(SCRIPT_NAME),
            endpoint: home.join("bridge").join("endpoint"),
        }
    }

    pub fn write_script(&self) -> io::Result<()> {
        write_private(&self.script, script(&self.endpoint).as_bytes(), 0o755)
    }

    pub fn publish(&self, port: u16, token: &str) -> io::Result<()> {
        write_private(
            &self.endpoint,
            format!("{port}\n{token}\n").as_bytes(),
            0o600,
        )
    }

    pub fn retire(&self) {
        let _ = fs::remove_file(&self.endpoint);
    }

    pub fn command(&self, mode: &str, event: &str) -> String {
        let script = quote(&self.script.to_string_lossy());
        if event.is_empty() {
            format!("[ -x {script} ] && {script} {mode} || true")
        } else {
            format!("[ -x {script} ] && {script} {mode} {event} || true")
        }
    }
}

pub fn ask_timeout_seconds() -> u32 {
    ASK_SECONDS + 60
}

pub fn new_token() -> io::Result<String> {
    let mut bytes = [0_u8; 32];
    fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn script(endpoint: &Path) -> String {
    let endpoint = quote(&endpoint.to_string_lossy());
    format!(
        "#!/bin/sh\n\
         [ -n \"${{{SESSION_VARIABLE}:-}}\" ] || exit 0\n\
         endpoint={endpoint}\n\
         [ -r \"$endpoint\" ] || exit 0\n\
         {{ IFS= read -r port && IFS= read -r token; }} < \"$endpoint\" || exit 0\n\
         curl=\"$(command -v curl)\" || exit 0\n\
         case \"$1\" in\n\
         ask) limit={ASK_SECONDS} ;;\n\
         status) limit=2 ;;\n\
         *) limit=5 ;;\n\
         esac\n\
         answer=\"$(\"$curl\" -s -m \"$limit\" -X POST -H 'Content-Type: application/json' -H 'Expect:' \\\n\
         -H \"Authorization: Bearer $token\" -H \"X-Usta-Session: ${SESSION_VARIABLE}\" \\\n\
         --data-binary @- \"http://127.0.0.1:$port/$1/${{2:-}}\" 2>/dev/null)\" || exit 0\n\
         [ \"$1\" = notify ] || printf '%s' \"$answer\"\n\
         exit 0\n"
    )
}

fn write_private(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let staged = path.with_extension("new");
    fs::write(&staged, bytes)?;
    restrict(&staged, mode)?;
    fs::rename(&staged, path)
}

#[cfg(unix)]
fn restrict(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn restrict(_: &Path, _: u32) -> io::Result<()> {
    Ok(())
}
