use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use ade_project::safe::{private_folder, replace_as};

pub const SCRIPT_NAME: &str = "usta-hook";
pub const SESSION_VARIABLE: &str = "USTA_SESSION";
pub const SESSION_HEADER: &str = "x-usta-session";
pub(crate) const ASK_SECONDS: u32 = 3_600;
pub(crate) const SILENCE_SECONDS: u64 = 30;
const GUARD_SECONDS: u32 = 2;
const STALLED_SECONDS: u32 = 30;
const CURL_TIMED_OUT: u8 = 28;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forwarder {
    pub script: PathBuf,
    pub endpoint: PathBuf,
    pub pass: PathBuf,
}

impl Forwarder {
    pub fn at(home: &Path) -> Self {
        Self {
            script: home.join("bin").join(SCRIPT_NAME),
            endpoint: home.join("bridge").join("endpoint"),
            pass: home.join("bridge").join("pass"),
        }
    }

    pub fn write_script(&self) -> io::Result<()> {
        if let Some(folder) = self.script.parent() {
            fs::create_dir_all(folder)?;
        }
        let text = script(&self.endpoint, &self.pass);
        replace_as(&self.script, text.as_bytes(), Some(0o755))
    }

    pub fn publish(&self, port: u16, token: &str) -> io::Result<()> {
        if let Some(folder) = self.endpoint.parent() {
            private_folder(folder)?;
        }
        let _ = fs::remove_file(self.stalled());
        let pass = format!("Authorization: Bearer {token}\n");
        replace_as(&self.pass, pass.as_bytes(), Some(0o600))?;
        replace_as(&self.endpoint, announcement(port).as_bytes(), Some(0o600))
    }

    pub fn retire(&self, port: u16) {
        if fs::read_to_string(&self.endpoint).is_ok_and(|text| text == announcement(port)) {
            let _ = fs::remove_file(&self.endpoint);
            let _ = fs::remove_file(&self.pass);
            let _ = fs::remove_file(self.stalled());
        }
    }

    pub fn stalled(&self) -> PathBuf {
        self.endpoint.with_extension("stalled")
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

fn announcement(port: u16) -> String {
    format!("{port}\n{}\n", std::process::id())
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

fn script(endpoint: &Path, pass: &Path) -> String {
    let endpoint = quote(&endpoint.to_string_lossy());
    let pass = quote(&pass.to_string_lossy());
    format!(
        "#!/bin/sh\n\
         [ -n \"${{{SESSION_VARIABLE}:-}}\" ] || exit 0\n\
         endpoint={endpoint}\n\
         pass={pass}\n\
         stalled=\"$endpoint.stalled\"\n\
         [ -r \"$endpoint\" ] && [ -r \"$pass\" ] || exit 0\n\
         {{ IFS= read -r port && IFS= read -r owner; }} < \"$endpoint\" || exit 0\n\
         kill -0 \"$owner\" 2>/dev/null || exit 0\n\
         curl=\"$(command -v curl)\" || exit 0\n\
         route=\"$1\"\n\
         quiet={ASK_SECONDS}\n\
         case \"$1\" in\n\
         ask) limit={ASK_SECONDS} quiet={SILENCE_SECONDS} ;;\n\
         guard) route=ask limit={GUARD_SECONDS} ;;\n\
         status) limit=2 ;;\n\
         *) limit=5 ;;\n\
         esac\n\
         if [ -e \"$stalled\" ]; then\n\
         case \"$1\" in guard | status)\n\
         since=0\n\
         {{ IFS= read -r since; }} < \"$stalled\"\n\
         [ $(($(date +%s) - ${{since:-0}})) -ge {STALLED_SECONDS} ] || exit 0 ;;\n\
         esac\n\
         fi\n\
         answer=\"$(\"$curl\" -s -m \"$limit\" --speed-limit 1 --speed-time \"$quiet\" \\\n\
         -X POST -H 'Content-Type: application/json' -H 'Expect:' \\\n\
         -H \"@$pass\" -H \"X-Usta-Session: ${SESSION_VARIABLE}\" \\\n\
         --data-binary @- \"http://127.0.0.1:$port/$route/${{2:-}}\" 2>/dev/null)\"\n\
         code=$?\n\
         if [ $code = {CURL_TIMED_OUT} ] && [ \"$1\" != ask ]; then\n\
         date +%s > \"$stalled\"\n\
         fi\n\
         [ $code = 0 ] || exit 0\n\
         [ ! -e \"$stalled\" ] || rm -f \"$stalled\"\n\
         [ \"$1\" = notify ] || printf '%s' \"${{answer#\"${{answer%%[! ]*}}\"}}\"\n\
         exit 0\n"
    )
}
