use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{self, PipeReader, Read as _};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;
use std::time::Duration;

use ade_bridge::told_whole;
use ade_core::{kill_group, leads_a_session, plain};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::watch;

use crate::command::command_line;
use crate::talk::Notes;

const SHELL: &str = "/bin/sh";
const USUAL: usize = 1024 * 1024;
const MOST: usize = 8 * 1024 * 1024;
const LAST_WORDS_COME_WITHIN: Duration = Duration::from_millis(300);
const FAILED: i32 = 1 << 8;

#[derive(Clone, Debug, Deserialize)]
struct Named {
    name: String,
    value: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Run {
    command: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env: Vec<Named>,
    #[serde(default)]
    cwd: Option<PathBuf>,
    #[serde(default)]
    output_byte_limit: Option<usize>,
    #[serde(skip)]
    folder: PathBuf,
}

impl Run {
    pub(crate) fn of(self, folder: &Path) -> Self {
        Self {
            folder: folder.to_owned(),
            ..self
        }
    }

    fn command(&self) -> String {
        let args: Vec<&str> = self.args.iter().map(String::as_str).collect();
        command_line(&self.command, &args)
    }

    pub(crate) fn line(&self) -> String {
        let variables = self.env.iter();
        let variables = variables.map(|named| (named.name.as_str(), named.value.as_str()));
        let runs_in = self.cwd.as_deref();
        told_whole(&self.command(), &self.folder, runs_in, variables)
    }
}

#[derive(Default)]
struct Printed {
    bytes: Vec<u8>,
    is_cut: bool,
}

impl Printed {
    fn takes(&mut self, more: &[u8], most: usize) {
        self.bytes.extend_from_slice(more);
        let over = self.bytes.len().saturating_sub(most);
        if over > 0 {
            let is_inside = |byte: &&u8| (**byte & 0b1100_0000) == 0b1000_0000;
            let inside = self.bytes[over..].iter().take_while(is_inside).count();
            self.bytes.drain(..over + inside);
            self.is_cut = true;
        }
    }
}

struct Shell {
    is_let_go: bool,
    leader: u32,
    printed: Arc<Mutex<Printed>>,
    ended: watch::Receiver<Option<ExitStatus>>,
}

fn held(printed: &Mutex<Printed>) -> MutexGuard<'_, Printed> {
    printed.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) struct Words(Arc<Mutex<Printed>>);

impl Words {
    pub(crate) fn so_far(&self) -> String {
        plain(&String::from_utf8_lossy(&held(&self.0).bytes))
    }
}

#[derive(Default)]
pub(crate) struct Shells {
    all: HashMap<String, Shell>,
    begun: u64,
    environment: Vec<(OsString, OsString)>,
    notes: Option<Notes>,
}

fn reads(mut from: PipeReader, printed: &Mutex<Printed>, most: usize) {
    let mut part = [0; 16 * 1024];
    loop {
        match from.read(&mut part) {
            Ok(0) => return,
            Ok(count) => held(printed).takes(&part[..count], most),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return,
        }
    }
}

pub(crate) fn told(status: ExitStatus) -> Value {
    json!({
        "exitCode": status.code(),
        "signal": status.signal().map(|signal| signal.to_string()),
    })
}

impl Shells {
    pub(crate) fn with(command: &Command, notes: Notes) -> Self {
        let known = command.get_envs();
        let known = known.filter_map(|(name, value)| Some((name.to_owned(), value?.to_owned())));
        Self {
            environment: known.collect(),
            notes: Some(notes),
            ..Self::default()
        }
    }

    pub(crate) fn begins(&mut self, run: &Run) -> io::Result<String> {
        let most = run.output_byte_limit.unwrap_or(USUAL).min(MOST);
        let (from, into) = io::pipe()?;
        let mut command = Command::new(SHELL);
        command
            .args(["-c", &run.command()])
            .env_clear()
            .envs(self.environment.iter().cloned())
            .envs(run.env.iter().map(|named| (&named.name, &named.value)))
            .current_dir(match &run.cwd {
                Some(there) => run.folder.join(there),
                None => run.folder.clone(),
            })
            .stdin(Stdio::null())
            .stdout(into.try_clone()?)
            .stderr(into);
        leads_a_session(&mut command);
        let mut child = command.spawn()?;
        if let Some(notes) = &self.notes {
            notes(child.id());
        }
        drop(command);
        let printed: Arc<Mutex<Printed>> = Arc::default();
        let (tells, ended) = watch::channel(None);
        let shell = Shell {
            is_let_go: false,
            leader: child.id(),
            printed: Arc::clone(&printed),
            ended,
        };
        let (tells_all, all_is_read) = mpsc::channel::<()>();
        thread::spawn(move || {
            reads(from, &printed, most);
            drop(tells_all);
        });
        thread::spawn(move || {
            let status = child.wait();
            let _ = all_is_read.recv_timeout(LAST_WORDS_COME_WITHIN);
            let status = status.unwrap_or_else(|_| ExitStatus::from_raw(FAILED));
            tells.send_replace(Some(status));
        });
        self.begun += 1;
        let name = format!("terminal-{}", self.begun);
        self.all.insert(name.clone(), shell);
        Ok(name)
    }

    pub(crate) fn words_of(&self, name: &str) -> Option<Words> {
        let shell = self.all.get(name)?;
        Some(Words(Arc::clone(&shell.printed)))
    }

    pub(crate) fn printed(&self, name: &str) -> Option<String> {
        self.words_of(name).map(|words| words.so_far())
    }

    pub(crate) fn output(&self, name: &str) -> Option<Value> {
        let shell = self.all.get(name)?;
        let status = shell.ended.borrow().map(told);
        let printed = held(&shell.printed);
        let mut said = json!({
            "output": String::from_utf8_lossy(&printed.bytes),
            "truncated": printed.is_cut,
        });
        if let Some(status) = status {
            said["exitStatus"] = status;
        }
        Some(said)
    }

    pub(crate) fn end_of(&self, name: &str) -> Option<watch::Receiver<Option<ExitStatus>>> {
        self.all.get(name).map(|shell| shell.ended.clone())
    }

    pub(crate) fn kills(&self, name: &str) -> bool {
        let shell = self.all.get(name);
        if let Some(shell) = shell {
            shell.ends();
        }
        shell.is_some()
    }

    pub(crate) fn lets_go_of(&mut self, name: &str) -> bool {
        let shell = self.all.get_mut(name).filter(|shell| !shell.is_let_go);
        let is_there = shell.is_some();
        if let Some(shell) = shell {
            shell.ends();
            shell.is_let_go = true;
        }
        is_there
    }

    pub(crate) fn turn_is_over(&mut self) {
        self.all.retain(|_, shell| !shell.is_let_go);
    }
}

impl Shell {
    fn ends(&self) {
        if self.ended.borrow().is_none() {
            kill_group(self.leader);
        }
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        self.ends();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(command: &str, args: &[&str]) -> Run {
        serde_json::from_value(json!({
            "command": command,
            "args": args,
            "env": [{ "name": "CART", "value": "full" }],
            "outputByteLimit": 64,
        }))
        .map(|run: Run| run.of(Path::new("/")))
        .unwrap()
    }

    async fn printed(run: &Run) -> Value {
        let mut shells = Shells::default();
        let name = shells.begins(run).unwrap();
        let mut end = shells.end_of(&name).unwrap();
        end.wait_for(Option::is_some).await.unwrap();
        shells.output(&name).unwrap()
    }

    #[tokio::test]
    async fn a_command_runs_with_its_words_apart_and_its_own_variables() {
        let said = printed(&run("printf", &["%s|", "a b", "it's"])).await;
        assert_eq!(said["output"], "a b|it's|");
        assert_eq!(said["exitStatus"]["exitCode"], 0);
        let said = printed(&run("echo $CART >&2; exit 3", &[])).await;
        assert_eq!(said["output"], "full\n");
        assert_eq!(said["exitStatus"]["exitCode"], 3);
    }

    #[tokio::test]
    async fn only_the_end_of_a_long_output_is_kept_and_no_letter_is_cut() {
        let said = printed(&run(
            "for i in 1 2 3 4 5 6 7 8 9; do echo корзина; done",
            &[],
        ))
        .await;
        let output = said["output"].as_str().unwrap();
        assert!(
            output.len() <= 64 && output.ends_with("корзина\n"),
            "{output}"
        );
        assert!(!output.contains('\u{fffd}'), "{output}");
        assert_eq!(said["truncated"], true);
    }

    #[tokio::test]
    async fn what_a_command_printed_stays_with_who_holds_it_when_the_shell_is_forgotten() {
        let mut shells = Shells::default();
        let name = shells.begins(&run("echo built", &[])).unwrap();
        let words = shells.words_of(&name).unwrap();
        let mut end = shells.end_of(&name).unwrap();
        end.wait_for(Option::is_some).await.unwrap();
        assert!(shells.lets_go_of(&name));
        shells.turn_is_over();
        assert_eq!(shells.printed(&name), None, "the shell is forgotten");
        assert_eq!(words.so_far(), "built\n");
    }

    #[tokio::test]
    async fn who_is_let_go_of_does_not_go_on() {
        let mut shells = Shells::default();
        let name = shells.begins(&run("sleep 300", &[])).unwrap();
        let mut end = shells.end_of(&name).unwrap();
        assert_eq!(shells.output(&name).unwrap().get("exitStatus"), None);
        assert!(shells.lets_go_of(&name) && !shells.lets_go_of(&name));
        let ended = *end.wait_for(Option::is_some).await.unwrap();
        assert!(ended.is_some_and(|status| status.signal() == Some(9)));
    }
}
