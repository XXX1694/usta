use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_core::guard::foreign::QUIET_TOOLS;
use ade_project::safe::{leads_outside, replace};
use serde_json::{Map, Value, json};

use crate::error::BridgeError;
use crate::forwarder::{Forwarder, SCRIPT_NAME, ask_timeout_seconds};

pub const OBSERVED: [&str; 19] = [
    "SessionStart",
    "SessionEnd",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "PermissionDenied",
    "Notification",
    "MessageDisplay",
    "StopFailure",
    "SubagentStart",
    "SubagentStop",
    "TaskCreated",
    "TaskCompleted",
    "PreCompact",
    "PostCompact",
    "CwdChanged",
    "Interrupt",
    "InstructionsLoaded",
];
const SETTINGS: &str = ".claude/settings.local.json";
pub const NO_HOOKS_AT_ALL: &str = "disableAllHooks";
const HOOKS: &str = "hooks";
const STATUS_LINE: &str = "statusLine";
const WAITING: &str = "Waiting for your answer in Usta";
const CHECKING: &str = "Running the project's checks in Usta";
const GUARDING: &str = "Checking the command in Usta";
const GUARDING_EDITS: &str = "Checking the edit in Usta";
const GUARDING_THE_REST: &str = "Checking the call in Usta";
const KEEPING: &str = "Remembering the files as they are";
const REMEMBERING: &str = "Reading what Usta kept about this session";
const EDITING_TOOLS: &str = "Edit|Write|MultiEdit|NotebookEdit";
const COMMAND_TOOL: &str = "Bash";
const OWN_TOOLS: &str = "mcp__usta__(?!open_app$).*";
const GUARD_SECONDS: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    Installed,
    Outdated,
    Missing,
    Unreadable,
}

#[derive(Clone, Debug)]
pub struct Installer {
    forwarder: Forwarder,
}

fn all_the_rest() -> String {
    let judged = [COMMAND_TOOL, EDITING_TOOLS, OWN_TOOLS];
    let quiet = QUIET_TOOLS.into_iter().chain(judged);
    let quiet: Vec<&str> = quiet.collect();
    format!("^(?!({})$)", quiet.join("|"))
}

impl Installer {
    pub fn new(forwarder: Forwarder) -> Self {
        Self { forwarder }
    }

    pub fn settings_path(root: &Path) -> PathBuf {
        root.join(SETTINGS)
    }

    pub fn install(&self, root: &Path) -> Result<(), BridgeError> {
        let path = Self::settings_path(root);
        let mut settings = read(&path)?.unwrap_or_default();
        self.strip(&mut settings);
        let hooks = settings
            .entry(HOOKS)
            .or_insert_with(|| Value::Object(Map::new()));
        let Some(hooks) = hooks.as_object_mut() else {
            return Err(unusable(&path, "\"hooks\" is not an object"));
        };
        for (event, group) in self.groups() {
            let entry = hooks.entry(event).or_insert_with(|| json!([]));
            let Some(groups) = entry.as_array_mut() else {
                return Err(unusable(&path, "a hook event is not a list"));
            };
            groups.push(group);
        }
        write(root, &path, &settings)?;
        keep_out_of_git(root)?;
        Ok(())
    }

    pub fn remove(&self, root: &Path) -> Result<(), BridgeError> {
        let path = Self::settings_path(root);
        let Some(mut settings) = read(&path)? else {
            return Ok(());
        };
        self.strip(&mut settings);
        if settings.is_empty() {
            fs::remove_file(&path)?;
            return Ok(());
        }
        write(root, &path, &settings)
    }

    pub fn health(&self, root: &Path) -> Health {
        let settings = match read(&Self::settings_path(root)) {
            Ok(Some(settings)) => settings,
            Ok(None) => return Health::Missing,
            Err(_) => return Health::Unreadable,
        };
        let installed = settings.get(HOOKS).and_then(Value::as_object);
        let ours: usize = installed.map_or(0, |hooks| {
            let groups = hooks.values().filter_map(Value::as_array).flatten();
            groups.filter(|group| is_ours(group)).count()
        });
        let mut current = 0;
        let wanted = self.groups();
        for (event, group) in &wanted {
            let groups = installed
                .and_then(|hooks| hooks.get(event))
                .and_then(Value::as_array);
            let Some(groups) = groups else { continue };
            current += usize::from(groups.contains(group));
        }
        let is_exact = current == wanted.len() && ours == wanted.len();
        let is_current = is_exact && !self.has_our_line(&settings);
        match (ours, is_current) {
            (_, true) => Health::Installed,
            (0, false) => Health::Missing,
            (_, false) => Health::Outdated,
        }
    }

    fn groups(&self) -> Vec<(String, Value)> {
        let mut groups: Vec<(String, Value)> = OBSERVED
            .iter()
            .map(|event| {
                let handler = json!({
                    "type": "command",
                    "command": self.forwarder.command("notify", event),
                    "async": true,
                });
                ((*event).to_owned(), json!({ "hooks": [handler] }))
            })
            .collect();
        let within = |mode: &str, seconds: u32, event: &str, message: &str| {
            json!({
                "type": "command",
                "command": self.forwarder.command(mode, event),
                "timeout": seconds,
                "statusMessage": message,
            })
        };
        let ask = |event: &str, message: &str| within("ask", ask_timeout_seconds(), event, message);
        let guard = |tools: &str, message: &str| {
            let handler = within("guard", GUARD_SECONDS, "PreToolUse", message);
            (
                "PreToolUse".to_owned(),
                json!({ "matcher": tools, "hooks": [handler] }),
            )
        };
        groups.push((
            "PermissionRequest".to_owned(),
            json!({ "hooks": [ask("PermissionRequest", WAITING)] }),
        ));
        groups.push(guard(COMMAND_TOOL, GUARDING));
        groups.push(guard(EDITING_TOOLS, GUARDING_EDITS));
        groups.push(guard(&all_the_rest(), GUARDING_THE_REST));
        groups.push((
            "SessionStart".to_owned(),
            json!({ "hooks": [within("guard", GUARD_SECONDS, "SessionStart", REMEMBERING)] }),
        ));
        groups.push((
            "UserPromptSubmit".to_owned(),
            json!({ "hooks": [within("keep", GUARD_SECONDS, "UserPromptSubmit", KEEPING)] }),
        ));
        groups.push((
            "SubagentStart".to_owned(),
            json!({ "hooks": [within("guard", GUARD_SECONDS, "SubagentStart", REMEMBERING)] }),
        ));
        groups.push((
            "Stop".to_owned(),
            json!({ "hooks": [ask("Stop", CHECKING)] }),
        ));
        groups
    }

    pub fn mends(&self, root: &Path) -> Result<Health, BridgeError> {
        let found = self.health(root);
        let is_to_mend = matches!(found, Health::Missing | Health::Outdated);
        if !is_to_mend || !root.is_dir() {
            return Ok(found);
        }
        self.install(root)?;
        Ok(self.health(root))
    }

    pub fn guards(&self, settings: &mut Map<String, Value>) {
        let mut events = Map::new();
        for (event, group) in self.groups() {
            let groups = events.entry(event).or_insert_with(|| json!([]));
            if let Some(groups) = groups.as_array_mut() {
                groups.push(group);
            }
        }
        settings.insert(HOOKS.to_owned(), Value::Object(events));
        settings.insert(NO_HOOKS_AT_ALL.to_owned(), Value::Bool(false));
    }

    pub fn for_one_session(&self) -> String {
        let mut settings = Map::new();
        settings.insert(STATUS_LINE.to_owned(), self.status_line());
        self.guards(&mut settings);
        Value::Object(settings).to_string()
    }

    pub fn beside_their_own_line(&self) -> String {
        let mut settings = Map::new();
        self.guards(&mut settings);
        Value::Object(settings).to_string()
    }

    fn strip(&self, settings: &mut Map<String, Value>) {
        strip_hooks(settings);
        if self.has_our_line(settings) {
            settings.remove(STATUS_LINE);
        }
    }

    fn has_our_line(&self, settings: &Map<String, Value>) -> bool {
        settings.get(STATUS_LINE) == Some(&self.status_line())
    }

    fn status_line(&self) -> Value {
        json!({ "type": "command", "command": self.forwarder.command("status", "") })
    }
}

fn is_ours(group: &Value) -> bool {
    group
        .get("hooks")
        .and_then(Value::as_array)
        .is_some_and(|handlers| handlers.iter().any(is_our_command))
}

fn is_our_command(handler: &Value) -> bool {
    handler
        .get("command")
        .and_then(Value::as_str)
        .is_some_and(|command| command.contains(SCRIPT_NAME))
}

fn strip_hooks(settings: &mut Map<String, Value>) {
    if let Some(hooks) = settings.get_mut("hooks").and_then(Value::as_object_mut) {
        for groups in hooks.values_mut().filter_map(Value::as_array_mut) {
            for group in groups.iter_mut() {
                if let Some(handlers) = group.get_mut("hooks").and_then(Value::as_array_mut) {
                    handlers.retain(|handler| !is_our_command(handler));
                }
            }
            groups.retain(|group| {
                group
                    .get("hooks")
                    .and_then(Value::as_array)
                    .is_none_or(|handlers| !handlers.is_empty())
            });
        }
        hooks.retain(|_, groups| groups.as_array().is_none_or(|groups| !groups.is_empty()));
        if hooks.is_empty() {
            settings.remove("hooks");
        }
    }
}

fn read(path: &Path) -> Result<Option<Map<String, Value>>, BridgeError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if text.trim().is_empty() {
        return Ok(Some(Map::new()));
    }
    match serde_json::from_str(&text) {
        Ok(Value::Object(settings)) => Ok(Some(settings)),
        Ok(_) => Err(unusable(path, "it is not a JSON object")),
        Err(error) => Err(unusable(path, &error.to_string())),
    }
}

fn write(root: &Path, path: &Path, settings: &Map<String, Value>) -> Result<(), BridgeError> {
    if leads_outside(root, path) {
        return Err(unusable(
            path,
            "it is a link to a place outside the project",
        ));
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut text = serde_json::to_string_pretty(settings)
        .map_err(|error| unusable(path, &error.to_string()))?;
    text.push('\n');
    replace(path, &text)?;
    Ok(())
}

fn keep_out_of_git(root: &Path) -> Result<(), BridgeError> {
    let info = root.join(".git").join("info");
    if !info.is_dir() || mentions(&root.join(".gitignore")) {
        return Ok(());
    }
    let exclude = info.join("exclude");
    if mentions(&exclude) || leads_outside(root, &exclude) {
        return Ok(());
    }
    let mut text = fs::read_to_string(&exclude).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(SETTINGS);
    text.push('\n');
    replace(&exclude, &text)?;
    Ok(())
}

fn mentions(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| {
        text.lines()
            .map(|line| line.trim().trim_start_matches('/'))
            .any(|line| line == SETTINGS || line == ".claude/" || line == ".claude")
    })
}

fn unusable(path: &Path, reason: &str) -> BridgeError {
    BridgeError::Settings {
        path: path.to_path_buf(),
        reason: reason.to_owned(),
    }
}
