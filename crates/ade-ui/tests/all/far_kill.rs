use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use ade_bridge::Forwarder;
use ade_core::{AgentStatus, PermissionDecision, SessionId, Store, TraceKind, TracePayload};
use ade_host::{Place, Stopped, holder};
use serde_json::{Value, json};
use tempfile::TempDir;

const USTA: &str = env!("CARGO_BIN_EXE_ade-ui");
const PATIENCE: Duration = Duration::from_secs(90);
const A_LOOK: Duration = Duration::from_millis(50);
const SHIPS: usize = 30;
pub const KILLED_AT: usize = 12;
const CONVERSATION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

const AGENT: &str = r#"#!/bin/sh
case "$*" in
*"exec claude"*) ;;
*"exec "*/claude*) ;;
*) exec /bin/sh "$@" ;;
esac
hook() {
  printf '{"hook_event_name":"%s","session_id":"@CONVERSATION@","cwd":"@SHOP@","permission_mode":"default"%s}' "$2" "$3" |
    '@HOOK@' "$1" "$2"
}
call() {
  printf ',"tool_name":"Bash","tool_use_id":"toolu_%s","tool_input":{"command":"make ship-%s"}' "$1" "$1"
}
echo "$$" >> '@ROOT@/started'
hook notify SessionStart ',"source":"startup"'
echo "ready for a prompt"
IFS= read -r prompt
printf '%s\n' "$prompt" > '@ROOT@/prompt'
hook notify UserPromptSubmit ',"prompt":"Count the ships"'
ship=0
while [ "$ship" -lt @SHIPS@ ]; do
  hook notify PreToolUse "$(call "$ship")"
  echo "ship $ship sails"
  hook notify PostToolUse "$(call "$ship"),\"tool_response\":{\"stdout\":\"sailed\",\"stderr\":\"\"}"
  ship=$((ship + 1))
  while [ "$ship" -eq @KILLED_AT@ ] && [ ! -e '@ROOT@/killed' ]; do sleep 0.05; done
done
hook ask PermissionRequest ',"tool_name":"Bash","tool_input":{"command":"make harbour"}' > '@ROOT@/answer.new'
mv '@ROOT@/answer.new' '@ROOT@/answer'
hook notify Stop ',"last_assistant_message":"All ships are counted"'
echo "the turn is over"
exec cat
"#;

pub struct House {
    folder: TempDir,
}

pub struct Usta {
    process: Child,
    door: PathBuf,
}

impl Drop for Usta {
    fn drop(&mut self) {
        self.process.kill().ok();
        self.process.wait().ok();
    }
}

impl Drop for House {
    fn drop(&mut self) {
        let Ok(runtime) = tokio::runtime::Runtime::new() else {
            return;
        };
        let _ = runtime.block_on(ade_host::stop(&self.place()));
    }
}

pub fn until<T>(what: &str, mut looks: impl FnMut() -> Option<T>) -> T {
    let begun = Instant::now();
    loop {
        if let Some(found) = looks() {
            return found;
        }
        assert!(begun.elapsed() < PATIENCE, "waited in vain for {what}");
        sleep(A_LOOK);
    }
}

fn executable(file: &Path, text: &str) {
    fs::write(file, text).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

impl House {
    pub fn stands() -> Self {
        let house = Self {
            folder: tempfile::tempdir().unwrap(),
        };
        for folder in ["home", "bin", "shop"] {
            fs::create_dir(house.at(folder)).unwrap();
        }
        let words = [
            ("@CONVERSATION@", CONVERSATION.to_owned()),
            ("@SHOP@", house.at("shop").display().to_string()),
            ("@ROOT@", house.folder.path().display().to_string()),
            ("@SHIPS@", SHIPS.to_string()),
            ("@KILLED_AT@", KILLED_AT.to_string()),
            (
                "@HOOK@",
                Forwarder::at(house.folder.path())
                    .script
                    .display()
                    .to_string(),
            ),
        ];
        let agent = words.iter().fold(AGENT.to_owned(), |text, (name, value)| {
            text.replace(name, value)
        });
        executable(&house.at("agent"), &agent);
        executable(
            &house.at("bin").join("claude"),
            "#!/bin/sh\necho '2.1.200 (Claude Code)'\n",
        );
        house
    }

    pub fn at(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    pub fn place(&self) -> Place {
        Place::of(self.folder.path())
    }

    pub fn store(&self) -> Store {
        Store::open(&self.at("usta.db")).unwrap()
    }

    pub fn opens(&self) -> Usta {
        let host = Path::new(USTA).with_file_name("usta-host");
        assert!(host.is_file(), "build it first: cargo build -p ade-host");
        let door = self.at("driver");
        let log = fs::File::create(self.at("window.log")).unwrap();
        let process = Command::new(USTA)
            .arg("--data")
            .arg(self.at("usta.db"))
            .arg(self.at("shop"))
            .env_clear()
            .env("HOME", self.at("home"))
            .env("SHELL", self.at("agent"))
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.at("bin").display()),
            )
            .env("TMPDIR", std::env::temp_dir())
            .env("USTA_HOST", "1")
            .env("GPUI_KIT_DRIVER", format!("socket:{}", door.display()))
            .env("GPUI_KIT_DRIVER_SIZE", "1440x900")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .unwrap();
        let usta = Usta { process, door };
        until("the window", || {
            let told = usta.tries("windows")?;
            told["windows"]
                .as_array()
                .is_some_and(|all| !all.is_empty())
                .then_some(())
        });
        usta
    }

    pub fn sails(&self, session: SessionId) -> Vec<String> {
        let rows = self.store().trace_events(session).unwrap();
        let commands = rows.iter().filter(|row| row.kind == TraceKind::Command);
        commands
            .filter_map(|row| match &row.payload {
                TracePayload::Command { command, .. } => Some(command.clone()),
                _ => None,
            })
            .filter(|command| command.starts_with("make ship-"))
            .collect()
    }

    pub fn decision(&self, session: SessionId) -> Option<Option<PermissionDecision>> {
        let rows = self.store().trace_events(session).unwrap();
        rows.iter().rev().find_map(|row| match &row.payload {
            TracePayload::Permission { decision, .. } => Some(*decision),
            _ => None,
        })
    }

    pub fn status(&self, session: SessionId) -> AgentStatus {
        self.store().session(session).unwrap().unwrap().agent_status
    }
}

impl Usta {
    pub fn tries(&self, order: &str) -> Option<Value> {
        let mut stream = UnixStream::connect(&self.door).ok()?;
        stream.set_read_timeout(Some(PATIENCE)).ok()?;
        writeln!(stream, "{order}").ok()?;
        let mut told = String::new();
        BufReader::new(stream).read_line(&mut told).ok()?;
        serde_json::from_str(&told).ok()
    }

    pub fn does(&self, order: &str) {
        let begun = Instant::now();
        loop {
            let told = self.tries(order);
            if told.as_ref().is_some_and(|told| told["ok"] == json!(true)) {
                return;
            }
            assert!(begun.elapsed() < PATIENCE, "{order}: {told:?}");
            sleep(A_LOOK);
        }
    }

    pub fn opens_the_form(&self) {
        until("the form of a new session with its project", || {
            let found = self.tries("find id:new-session-start")?;
            let button = found["elements"].get(0);
            if button.is_some_and(|button| button["disabled"] != json!(true)) {
                return Some(());
            }
            self.tries(match button {
                Some(_) => "key escape",
                None => "key cmd-n",
            });
            sleep(Duration::from_secs(1));
            None
        });
    }

    pub fn dies(mut self) {
        self.process.kill().unwrap();
        self.process.wait().unwrap();
    }
}

fn lives(process: &str) -> bool {
    let told = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", process])
        .output()
        .unwrap();
    let told = String::from_utf8(told.stdout).unwrap();
    !told.trim().is_empty() && !told.trim().starts_with('Z')
}

#[test]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
fn sharp_a_killed_window_costs_the_agent_nothing_and_the_next_one_answers_its_card() {
    let house = House::stands();
    let first = house.opens();
    first.opens_the_form();
    first.does("click id:new-session-start");
    until("the agent", || house.at("started").exists().then_some(()));
    first.does("click id:composer");
    first.does("type Count the ships");
    first.does("key enter");
    let session = until("the turn to be half done", || {
        let all = house.store().sessions().unwrap();
        let known = all.first()?.id;
        (house.sails(known).len() == KILLED_AT).then_some(known)
    });
    let host = holder(&house.place()).unwrap().unwrap();
    first.dies();
    fs::write(house.at("killed"), "").unwrap();

    until("the agent to ask while nobody looks", || {
        (house.decision(session) == Some(None)).then_some(())
    });
    assert_eq!(holder(&house.place()).unwrap(), Some(host), "the same host");
    let expected: Vec<String> = (0..SHIPS).map(|ship| format!("make ship-{ship}")).collect();
    assert_eq!(house.sails(session), expected, "each once and in order");
    assert_eq!(house.status(session), AgentStatus::NeedsYou);
    let agent = fs::read_to_string(house.at("started")).unwrap();
    assert!(lives(agent.trim()));
    assert!(
        !house.at("answer").exists(),
        "nobody answered for the person"
    );

    let second = house.opens();
    let answer = until("the answer", || {
        second.tries("click label:Allow");
        sleep(Duration::from_secs(1));
        fs::read_to_string(house.at("answer")).ok()
    });
    assert!(answer.contains("\"allow\""), "{answer}");
    until("the turn to end", || {
        let is_over = house.status(session) != AgentStatus::Working;
        (is_over && house.decision(session) == Some(Some(PermissionDecision::AllowOnce)))
            .then_some(())
    });
    assert_eq!(house.sails(session), expected, "nothing is told twice");
    let sessions: BTreeSet<SessionId> = house
        .store()
        .sessions()
        .unwrap()
        .iter()
        .map(|it| it.id)
        .collect();
    assert_eq!(sessions, BTreeSet::from([session]));
    let started = fs::read_to_string(house.at("started")).unwrap();
    assert_eq!(started, agent, "it was not started a second time");
    second.dies();
    assert!(lives(agent.trim()));

    let runtime = tokio::runtime::Runtime::new().unwrap();
    let stopped = runtime.block_on(ade_host::stop(&house.place())).unwrap();
    assert_eq!(stopped, Stopped::Agents(1));
    assert!(!lives(agent.trim()));
}
