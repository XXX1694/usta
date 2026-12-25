use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use ade_core::HELD_BY;
use ade_project::safe::{private_folder, replace_as};
use tokio::process::Command;

use crate::denial::denied;
use crate::doorstep::Doorstep;
use crate::refusals::{FROZEN, NOBODY_CHECKS, NOT_CHECKED};

pub const SCRIPT_NAME: &str = "usta-hook";
pub const SESSION_VARIABLE: &str = "USTA_SESSION";
pub const NO_SUGGESTIONS: (&str, &str) = ("CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION", "false");
pub const SESSION_HEADER: &str = "x-usta-session";
pub(crate) const ASK_HEADER: &str = "x-usta-ask";
pub(crate) const PHONE_HEADER: &str = "x-usta-bridge";
const PHONE_VARIABLE: &str = "CLAUDE_CODE_BRIDGE_SESSION_ID";
pub(crate) const ASK_SECONDS: u32 = 43_200;
const MODES: [&str; 5] = ["ask", "guard", "keep", "notify", "status"];
const TRIES_AT_A_SOCKET: u32 = 8;
const PAUSE_SECONDS: u32 = 10;
const MOST_SILENT: u32 = 3;
const GUARD_SECONDS: u32 = 2;
const KEEP_SECONDS: u32 = 7;
pub(crate) const STALLED_SECONDS: u32 = 30;
const LONGEST_SILENCE: u32 = 60;
const LONGEST_GAP: u32 = 20;
const SILENCE_IS_FORGOTTEN: u32 = 600;
const CURL_TIMED_OUT: u8 = 28;
const CURL_WAS_REFUSED: u8 = 22;
const CURL_LOST_USTA: &str = "7|52|55|56";
const CURL_FOUND_NOBODY: u8 = 7;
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

    pub fn publish(&self, doorstep: impl Into<Doorstep>, token: &str) -> io::Result<()> {
        let announced = announcement(&doorstep.into());
        if let Some(folder) = self.endpoint.parent() {
            private_folder(folder)?;
        }
        self.forget_marks();
        replace_as(&self.pass, pass_of(token).as_bytes(), Some(0o600))?;
        replace_as(&self.endpoint, announced.as_bytes(), Some(0o600))
    }

    pub(crate) fn says(&self, doorstep: &Doorstep, token: &str) -> bool {
        let is_so = |file: &Path, text: String| fs::read_to_string(file).is_ok_and(|it| it == text);
        is_so(&self.endpoint, announcement(doorstep)) && is_so(&self.pass, pass_of(token))
    }

    pub(crate) fn is_gone(&self) -> bool {
        !self.endpoint.exists() || !self.pass.exists()
    }

    pub fn retire(&self, doorstep: &Doorstep, token: &str) {
        let ours = announcement(doorstep);
        let is_anothers = |pass: String| pass != pass_of(token);
        let is_ours = fs::read_to_string(&self.endpoint).is_ok_and(|text| text == ours)
            && !fs::read_to_string(&self.pass).is_ok_and(is_anothers);
        if is_ours {
            let _ = fs::remove_file(&self.endpoint);
            let _ = fs::remove_file(&self.pass);
            self.forget_marks();
        }
    }

    fn forget_marks(&self) {
        for mark in [self.stalled(), self.frozen(), self.unheard()] {
            let _ = fs::remove_file(mark);
        }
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

    pub fn frozen(&self) -> PathBuf {
        self.endpoint.with_extension("frozen")
    }

    pub fn unheard(&self) -> PathBuf {
        self.endpoint.with_extension("unheard")
    }

    pub fn rested(&self) -> PathBuf {
        self.endpoint.with_extension("rested")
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

fn announcement(doorstep: &Doorstep) -> String {
    format!("{}\n{}\n", doorstep.line(), std::process::id())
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
    let still = quote(&denied(FROZEN).to_string());
    let nobody = quote(&denied(NOBODY_CHECKS).to_string());
    format!(
        r#"#!/bin/sh
[ -n "${{{SESSION_VARIABLE}:-}}" ] || exit 0
endpoint={endpoint}
pass={pass}
stalled="$endpoint.stalled"
frozen="$endpoint.frozen"
unheard="$endpoint.unheard"
rested="$endpoint.rested"
gone="$endpoint.gone-$1"
pause={PAUSE_SECONDS}
patience={TRIES_OF_A_QUESTION}
[ -e "$endpoint" ] || exit 0
curl="$(command -v curl)" || exit 0
phone="${{{PHONE_VARIABLE}:-}}"
case "$phone" in *[!A-Za-z0-9_-]*) phone= ;; esac

is_a_number() {{
  case "$1" in
  '' | 0* | *[!0-9]* | ???????????*) return 1 ;;
  esac
}}

finds_usta() {{
  [ -r "$endpoint" ] && [ -r "$pass" ] || return 1
  {{ IFS= read -r door && IFS= read -r owner; }} < "$endpoint" || return 1
  is_a_number "$owner" && kill -0 "$owner" 2>/dev/null || return 1
  if is_a_number "$door"; then
    socket= usta="http://127.0.0.1:$door"
  else
    [ -S "$door" ] && [ ! -L "${{door%/*}}" ] || return 1
    socket="$door" usta=http://usta
  fi
}}

call() {{
  exec "$curl" -q --noproxy '*' ${{socket:+--unix-socket "$socket"}} -s -f -m "$1" -X POST -H 'Content-Type: application/json' -H 'Expect:' -H "@$pass" -H "X-Usta-Session: ${SESSION_VARIABLE}" ${{ask:+-H "X-Usta-Ask: $ask"}} ${{phone:+-H "X-Usta-Bridge: $phone"}} --data-binary @- "$usta/$2" 2>/dev/null
}}

is_recent() {{
  [ -e "$1" ] || return 1
  since=
  {{ IFS= read -r since; }} < "$1"
  is_a_number "$since" || return 1
  age=$(($(date +%s) - since))
  [ "$age" -ge 0 ] && [ "$age" -lt {STALLED_SECONDS} ]
}}

rests() {{
  since="$(date +%s)"
  echo "$since" > "$stalled"
  echo "$since" >> "$rested"
}}

is_heard() {{
  [ ! -e "$unheard" ] || rm -f "$unheard"
  [ ! -e "$frozen" ] || rm -f "$frozen"
  [ -e "$stalled" ] || return 0
  since=
  {{ IFS= read -r since; }} < "$stalled"
  ! is_a_number "$since" || echo "$since $(date +%s)" >> "$rested"
  rm -f "$stalled"
}}

counts_the_silence() {{
  now="$(date +%s)" last= silence=
  [ ! -e "$unheard" ] || {{ IFS=' ' read -r last silence; }} < "$unheard"
  if is_a_number "$last" && is_a_number "$silence"; then
    gap=$((now - last))
    if [ "$gap" -lt 0 ] || [ "$gap" -ge {SILENCE_IS_FORGOTTEN} ]; then
      silence=1
    elif [ "$gap" -gt {LONGEST_GAP} ]; then
      silence=$((silence + {LONGEST_GAP}))
    else
      silence=$((silence + gap))
    fi
  else
    silence=1
  fi
  echo "$now $silence" > "$unheard.$$" && mv -f "$unheard.$$" "$unheard"
}}

needs_its_host() {{
  door= owner=
  [ ! -r "$endpoint" ] || {{ IFS= read -r door && IFS= read -r owner; }} < "$endpoint"
  case "$1:$door" in
  "guard PreToolUse:/"*) [ -n "$owner" ] && [ "${{{HELD_BY}:-}}" = "$owner" ] ;;
  *) return 1 ;;
  esac
}}

lets_go() {{
  ! needs_its_host "$1" || printf '%s' {nobody}
  exit 0
}}

sends() {{
  if [ -z "$socket" ]; then
    call "$@"
  else
    printf '%s' "$body" | call "$@"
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
    if "$curl" -q --noproxy '*' ${{socket:+--unix-socket "$socket"}} -s -f -m 3 -H "@$pass" -H "X-Usta-Session: ${SESSION_VARIABLE}" "$usta/alive"; then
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

ask= what="$1 ${{2:-}}" guards=no route="$1" limit=5 patience={TRIES_OF_A_NOTE}
[ "$what" != "guard PreToolUse" ] || guards=yes
case "$1" in
guard) route=ask limit={GUARD_SECONDS} patience={TRIES_OF_A_GUARD} ;;
keep) route=ask limit={KEEP_SECONDS} patience={TRIES_OF_A_GUARD} ;;
status) limit=2 patience=1 ;;
esac
if [ "$1" != notify ] && ! needs_its_host "$what"; then
  ! is_recent "$stalled" || exit 0
  [ $guards = yes ] || ! is_recent "$frozen" || exit 0
fi
waits_for_usta "$patience" || lets_go "$what"
[ -z "$socket" ] || body="$(cat)"
answer="$(sends "$limit" "$route/${{2:-}}")"
code=$?
again=0
while [ $code = {CURL_FOUND_NOBODY} ] && [ -n "$socket" ] && [ "$again" -lt {TRIES_AT_A_SOCKET} ] && finds_usta; do
  again=$((again + 1))
  sleep 0.1
  answer="$(sends "$limit" "$route/${{2:-}}")"
  code=$?
done
refusal={refusal}
if [ $code = {CURL_TIMED_OUT} ]; then
  reached="$("$curl" -q --noproxy '*' ${{socket:+--unix-socket "$socket"}} -s -f -o /dev/null -m 1 -w '%{{time_connect}}' -H "@$pass" "$usta/alive")"
  case "$?:$reached" in
  {CURL_TIMED_OUT}:*[1-9]*)
    refusal={still}
    date +%s > "$frozen"
    ;;
  esac
fi
if [ $code != 0 ]; then
  finds_usta || lets_go "$what"
  [ $code != {CURL_FOUND_NOBODY} ] || ! needs_its_host "$what" || lets_go "$what"
  [ $guards$code != no{CURL_WAS_REFUSED} ] || exit 0
  counts_the_silence
  [ $guards = yes ] || exit 0
  if [ "$silence" -gt {LONGEST_SILENCE} ]; then
    needs_its_host "$what" || rests
    lets_go "$what"
  fi
  printf '%s' "$refusal"
  exit 0
fi
is_heard
[ "$1" = notify ] || printf '%s' "$answer"
exit 0
"#
    )
}
