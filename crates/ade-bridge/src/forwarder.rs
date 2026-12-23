use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use ade_project::safe::{private_folder, replace_as};

pub const SCRIPT_NAME: &str = "usta-hook";
pub const SESSION_VARIABLE: &str = "USTA_SESSION";
pub const SESSION_HEADER: &str = "x-usta-session";
pub(crate) const ASK_SECONDS: u32 = 3_600;
const PAUSE_SECONDS: u32 = 10;
const MOST_SILENT: u32 = 3;
const GUARD_SECONDS: u32 = 2;
const KEEP_SECONDS: u32 = 7;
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
        if fs::read_to_string(&self.script).is_ok_and(|written| written == text) {
            return Ok(());
        }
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
        r#"#!/bin/sh
[ -n "${{{SESSION_VARIABLE}:-}}" ] || exit 0
endpoint={endpoint}
pass={pass}
stalled="$endpoint.stalled"
pause={PAUSE_SECONDS}
[ -r "$endpoint" ] && [ -r "$pass" ] || exit 0
{{ IFS= read -r port && IFS= read -r owner; }} < "$endpoint" || exit 0
kill -0 "$owner" 2>/dev/null || exit 0
curl="$(command -v curl)" || exit 0
usta="http://127.0.0.1:$port"

call() {{
  exec "$curl" -s -m "$1" -X POST -H 'Content-Type: application/json' -H 'Expect:'     -H "@$pass" -H "X-Usta-Session: ${SESSION_VARIABLE}" --data-binary @- "$usta/$2" 2>/dev/null
}}

watch() {{
  silent=0
  while :; do
    sleep "$pause" & nap=$!
    trap 'kill "$nap" 2>/dev/null; exit 0' TERM
    wait "$nap"
    kill -0 "$1" 2>/dev/null || exit 0
    if "$curl" -s -f -m 3 "$usta/alive"; then
      silent=0
    else
      silent=$((silent + 1))
    fi
    if [ "$silent" -ge {MOST_SILENT} ]; then
      kill "$1" 2>/dev/null
      exit 0
    fi
  done
}}

if [ "$1" = ask ]; then
  exec 3<&0
  (call {ASK_SECONDS} "ask/${{2:-}}") <&3 &
  asked=$!
  (watch "$asked") </dev/null >/dev/null 2>&1 &
  watching=$!
  exec 3<&-
  trap 'kill "$asked" "$watching" 2>/dev/null; exit 0' TERM INT HUP
  wait "$asked"
  kill "$watching" 2>/dev/null
  exit 0
fi

route="$1"
limit=5
case "$1" in
guard) route=ask limit={GUARD_SECONDS} ;;
keep) route=ask limit={KEEP_SECONDS} ;;
status) limit=2 ;;
esac
if [ -e "$stalled" ] && [ "$1" != notify ]; then
  since=0
  {{ IFS= read -r since; }} < "$stalled"
  [ $(($(date +%s) - ${{since:-0}})) -ge {STALLED_SECONDS} ] || exit 0
fi
answer="$(call "$limit" "$route/${{2:-}}")"
code=$?
if [ $code = {CURL_TIMED_OUT} ] && ! "$curl" -s -f -m 1 "$usta/alive"; then
  date +%s > "$stalled"
fi
[ $code = 0 ] || exit 0
[ ! -e "$stalled" ] || rm -f "$stalled"
[ "$1" = notify ] || printf '%s' "$answer"
exit 0
"#
    )
}
