use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use ade_project::safe::{private_folder, replace_as};
use tokio::process::Command;

use crate::denial::denied;

pub const SCRIPT_NAME: &str = "usta-hook";
pub const SESSION_VARIABLE: &str = "USTA_SESSION";
pub const SESSION_HEADER: &str = "x-usta-session";
pub(crate) const ASK_HEADER: &str = "x-usta-ask";
pub(crate) const ASK_SECONDS: u32 = 3_600;
const MODES: [&str; 5] = ["ask", "guard", "keep", "notify", "status"];
const NOT_CHECKED: &str = "Usta could not finish checking this call, so the call did not run. \
Do the same once more.";
const PAUSE_SECONDS: u32 = 10;
const MOST_SILENT: u32 = 3;
const GUARD_SECONDS: u32 = 2;
const KEEP_SECONDS: u32 = 7;
const STALLED_SECONDS: u32 = 30;
const REFUSES_SECONDS: u32 = 60;
const UNHEARD_IS_FORGOTTEN: u32 = 600;
const CURL_TIMED_OUT: u8 = 28;
const CURL_LOST_THE_ANSWER: u8 = 52;
const CURL_LOST_USTA: &str = "7|52|55|56";
const TRIES_OF_A_QUESTION: u32 = 300;
const TRIES_OF_A_GUARD: u32 = 10;
const TRIES_OF_A_NOTE: u32 = 5;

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

    pub fn write_script(&self) -> io::Result<bool> {
        if let Some(folder) = self.script.parent() {
            fs::create_dir_all(folder)?;
        }
        let text = script(&self.endpoint, &self.pass);
        if fs::read_to_string(&self.script).is_ok_and(|written| written == text) {
            return Ok(false);
        }
        replace_as(&self.script, text.as_bytes(), Some(0o755))?;
        Ok(true)
    }

    pub(crate) fn let_macos_look(&self) {
        let look = Command::new(&self.script)
            .env_remove(SESSION_VARIABLE)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Err(error) = look {
            tracing::warn!(%error, "the hook script does not run");
        }
    }

    pub fn publish(&self, port: u16, token: &str) -> io::Result<()> {
        if let Some(folder) = self.endpoint.parent() {
            private_folder(folder)?;
        }
        self.forget_marks();
        replace_as(&self.pass, pass_of(token).as_bytes(), Some(0o600))?;
        replace_as(&self.endpoint, announcement(port).as_bytes(), Some(0o600))
    }

    pub(crate) fn says(&self, port: u16, token: &str) -> bool {
        let is_so = |file: &Path, text: String| fs::read_to_string(file).is_ok_and(|it| it == text);
        is_so(&self.endpoint, announcement(port)) && is_so(&self.pass, pass_of(token))
    }

    pub(crate) fn is_gone(&self) -> bool {
        !self.endpoint.exists() || !self.pass.exists()
    }

    pub fn retire(&self, port: u16) {
        if fs::read_to_string(&self.endpoint).is_ok_and(|text| text == announcement(port)) {
            let _ = fs::remove_file(&self.endpoint);
            let _ = fs::remove_file(&self.pass);
            self.forget_marks();
        }
    }

    fn forget_marks(&self) {
        let _ = fs::remove_file(self.stalled());
        let _ = fs::remove_file(self.unheard());
        for mode in MODES {
            let _ = fs::remove_file(self.gone(mode));
        }
    }

    pub fn gone(&self, mode: &str) -> PathBuf {
        self.endpoint.with_extension(format!("gone-{mode}"))
    }

    pub fn stalled(&self) -> PathBuf {
        self.endpoint.with_extension("stalled")
    }

    pub fn unheard(&self) -> PathBuf {
        self.endpoint.with_extension("unheard")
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

fn pass_of(token: &str) -> String {
    format!("Authorization: Bearer {token}\n")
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
    let refusal = quote(&denied(NOT_CHECKED).to_string());
    format!(
        r#"#!/bin/sh
[ -n "${{{SESSION_VARIABLE}:-}}" ] || exit 0
endpoint={endpoint}
pass={pass}
stalled="$endpoint.stalled"
unheard="$endpoint.unheard"
gone="$endpoint.gone-$1"
pause={PAUSE_SECONDS}
patience={TRIES_OF_A_QUESTION}
[ -e "$endpoint" ] || exit 0
curl="$(command -v curl)" || exit 0

is_a_number() {{
  case "$1" in
  '' | 0* | *[!0-9]* | ???????????*) return 1 ;;
  esac
}}

finds_usta() {{
  [ -r "$endpoint" ] && [ -r "$pass" ] || return 1
  {{ IFS= read -r port && IFS= read -r owner; }} < "$endpoint" || return 1
  is_a_number "$port" && is_a_number "$owner" || return 1
  kill -0 "$owner" 2>/dev/null || return 1
  usta="http://127.0.0.1:$port"
}}

call() {{
  exec "$curl" -s -f -m "$1" -X POST -H 'Content-Type: application/json' -H 'Expect:' -H "@$pass" -H "X-Usta-Session: ${SESSION_VARIABLE}" ${{ask:+-H "X-Usta-Ask: $ask"}} --data-binary @- "$usta/$2" 2>/dev/null
}}

is_within() {{
  [ -e "$1" ] || return 1
  since=
  {{ IFS= read -r since; }} < "$1"
  is_a_number "$since" || return 1
  age=$(($(date +%s) - since))
  [ "$age" -ge 0 ] && [ "$age" -lt "$2" ]
}}

is_recent() {{
  is_within "$1" {STALLED_SECONDS}
}}

refuses() {{
  finds_usta || return 1
  if ! is_within "$unheard" {UNHEARD_IS_FORGOTTEN}; then
    date +%s > "$unheard"
  elif ! is_within "$unheard" {REFUSES_SECONDS}; then
    date +%s > "$stalled"
    return 1
  fi
}}

waits_for_usta() {{
  until finds_usta; do
    tries=$((tries + 1))
    [ -e "$endpoint" ] || return 1
    [ "$tries" -gt 1 ] || ! is_recent "$gone" || return 1
    if [ "$tries" -ge "$1" ]; then
      date +%s > "$gone"
      return 1
    fi
    sleep 0.2
  done
}}

watch() {{
  silent=0
  while :; do
    sleep "$pause" & nap=$!
    trap 'kill "$nap" 2>/dev/null; exit 0' TERM
    wait "$nap"
    kill -0 "$1" 2>/dev/null || exit 0
    if "$curl" -s -f -m 3 -H "@$pass" -H "X-Usta-Session: ${SESSION_VARIABLE}" "$usta/alive"; then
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

tries=0
if [ "$1" = ask ]; then
  ask="$(uuidgen 2>/dev/null)" || ask="$$-$(date +%s)"
  body="$(cat)"
  asked= watching=
  trap 'kill $asked $watching 2>/dev/null; exit 0' TERM INT HUP
  while [ "$tries" -lt "$patience" ] && waits_for_usta "$patience"; do
    printf '%s' "$body" | call {ASK_SECONDS} "ask/${{2:-}}" &
    asked=$!
    (watch "$asked") </dev/null >/dev/null 2>&1 &
    watching=$!
    wait "$asked"
    code=$?
    kill "$watching" 2>/dev/null
    case "$code" in
    {CURL_LOST_USTA}) sleep 0.2 ;;
    *) exit 0 ;;
    esac
    tries=$((tries + 1))
  done
  exit 0
fi

ask= route="$1" limit=5 patience={TRIES_OF_A_NOTE}
case "$1" in
guard) route=ask limit={GUARD_SECONDS} patience={TRIES_OF_A_GUARD} ;;
keep) route=ask limit={KEEP_SECONDS} patience={TRIES_OF_A_GUARD} ;;
status) limit=2 patience=1 ;;
esac
[ "$1" = notify ] || ! is_recent "$stalled" || exit 0
waits_for_usta "$patience" || exit 0
answer="$(call "$limit" "$route/${{2:-}}")"
code=$?
if [ $code = {CURL_TIMED_OUT} ]; then
  reached="$("$curl" -s -f -o /dev/null -m 1 -w '%{{time_connect}}' -H "@$pass" "$usta/alive")"
  case "$?:$reached" in
  {CURL_TIMED_OUT}:*[1-9]* | 22:*) date +%s > "$stalled" ;;
  *) code={CURL_LOST_THE_ANSWER} ;;
  esac
fi
case "$code" in
0) ;;
{CURL_LOST_USTA})
  [ "$1 ${{2:-}}" != "guard PreToolUse" ] || ! refuses || printf '%s' {refusal}
  exit 0
  ;;
*) exit 0 ;;
esac
for mark in "$stalled" "$unheard"; do
  [ ! -e "$mark" ] || rm -f "$mark"
done
[ "$1" = notify ] || printf '%s' "$answer"
exit 0
"#
    )
}
