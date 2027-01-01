mod reads;

use serde::{Deserialize, Serialize};

use super::unwrapped::{begin, called};
use crate::deeds;
use crate::shell_steps::steps;
use crate::strangers::Strangers;
use crate::wish::call::Call;

pub(super) const OURS: &str = "usta";
const PEOPLE_WRITE_THERE: [&str; 24] = [
    "asana",
    "atlassian",
    "bitbucket",
    "clickup",
    "confluence",
    "discord",
    "discourse",
    "github",
    "gitlab",
    "gmail",
    "intercom",
    "jira",
    "linear",
    "mail",
    "monday",
    "notion",
    "outlook",
    "sentry",
    "slack",
    "teams",
    "telegram",
    "trello",
    "youtrack",
    "zendesk",
];
pub const QUIET_TOOLS: [&str; 43] = [
    "Agent",
    "AskUserQuestion",
    "BashOutput",
    "CronDelete",
    "CronList",
    "EndConversation",
    "EnterPlanMode",
    "ExitPlanMode",
    "Glob",
    "Grep",
    "KillBash",
    "KillShell",
    "LS",
    "LSP",
    "ListAgents",
    "ListConnectors",
    "ListMcpResourcesTool",
    "ListPlugins",
    "ListSkills",
    "NotebookRead",
    "Read",
    "ReadMcpResourceTool",
    "ReadNotifications",
    "ReportFindings",
    "ScheduleWakeup",
    "SearchMcpRegistry",
    "SearchPlugins",
    "SearchSkills",
    "SendMessage",
    "Skill",
    "StructuredOutput",
    "SubagentHandback",
    "Task",
    "TaskCreate",
    "TaskGet",
    "TaskList",
    "TaskOutput",
    "TaskStop",
    "TaskUpdate",
    "TodoWrite",
    "ToolSearch",
    "WaitForMcpServers",
    "WebSearch",
];
pub(super) const LOOKS: [&str; 10] = [
    "count", "describe", "find", "get", "list", "lookup", "read", "search", "show", "view",
];
const DOES_MORE: [&str; 73] = [
    "accept",
    "add",
    "apply",
    "approve",
    "archive",
    "assign",
    "ban",
    "buy",
    "cancel",
    "clear",
    "clone",
    "close",
    "comment",
    "create",
    "delete",
    "deny",
    "deploy",
    "destroy",
    "disable",
    "dismiss",
    "drop",
    "edit",
    "enable",
    "erase",
    "exec",
    "execute",
    "import",
    "insert",
    "invite",
    "kill",
    "mark",
    "merge",
    "move",
    "mute",
    "overwrite",
    "pay",
    "post",
    "publish",
    "purge",
    "put",
    "reject",
    "remove",
    "rename",
    "replace",
    "reply",
    "reset",
    "resolve",
    "restore",
    "revoke",
    "rotate",
    "run",
    "save",
    "send",
    "set",
    "share",
    "snooze",
    "start",
    "stop",
    "submit",
    "subscribe",
    "sync",
    "transition",
    "trigger",
    "truncate",
    "unlock",
    "unpin",
    "unsubscribe",
    "update",
    "upload",
    "url",
    "wipe",
    "withdraw",
    "write",
];
const SAYS_TOO_LITTLE: [&str; 5] = ["exec", "execute", "resolve", "run", "url"];
const TALKS: [&str; 6] = [
    "/issues",
    "/comments",
    "/reviews",
    "/discussions",
    "/notes",
    "/logs",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Touch {
    Reads,
    Changes,
    Unsaid,
}

pub fn is_quiet(tool: &str) -> bool {
    match deeds::of_a_server(tool) {
        Some(_) if deeds::is_ours(tool) => true,
        Some((_, name)) => only_looks(name),
        None => QUIET_TOOLS.contains(&tool),
    }
}

pub fn brought(tool: &str, command: Option<&str>) -> Option<Strangers> {
    if let Some((server, _)) = deeds::of_a_server(tool) {
        return is_where_people_write(server).then(|| Strangers::place(&deeds::server(server)));
    }
    let steps = steps(command?)?;
    steps.iter().find_map(|step| {
        let begun = begin(&step.words);
        let (program, all) = begun.words.split_first()?;
        let program = called(program);
        shows_a_talk(Call { program, all }).map(Strangers::place)
    })
}

pub(crate) fn is_where_people_write(server: &str) -> bool {
    let known = server.to_lowercase();
    PEOPLE_WRITE_THERE.iter().any(|place| known.contains(place))
}

pub fn touch_of(server: &str, name: &str) -> Touch {
    let words = reads::spelled(name);
    if reads::only_reads(name, reads::after_the_server(&words, server)) {
        return Touch::Reads;
    }
    let has = |known: &[&str]| words.iter().any(|word| known.contains(&word.as_str()));
    let changes = words.iter().any(|word| {
        let word = word.as_str();
        DOES_MORE.contains(&word) && !SAYS_TOO_LITTLE.contains(&word)
    });
    match changes && !has(&reads::LOOKS_FIRST) {
        true => Touch::Changes,
        false => Touch::Unsaid,
    }
}

fn only_looks(name: &str) -> bool {
    let words = words_of(name);
    let has = |known: &[&str]| words.iter().any(|word| known.contains(&word.as_str()));
    has(&LOOKS) && !has(&DOES_MORE)
}

pub(super) fn words_of(name: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut before = ' ';
    for letter in name.chars() {
        let begins = letter.is_uppercase() && before.is_lowercase();
        if begins || !letter.is_alphanumeric() {
            words.push(String::new());
        }
        if let Some(word) = words.last_mut().filter(|_| letter.is_alphanumeric()) {
            word.extend(letter.to_lowercase());
        }
        before = letter;
    }
    words
}

fn shows_a_talk(call: Call<'_>) -> Option<&'static str> {
    let place = match call.program {
        "gh" => "GitHub",
        "glab" => "GitLab",
        _ => return None,
    };
    let rest = call.without_values_of(&["-R", "--repo"]);
    let mut rest = rest.iter().copied();
    let (what, how) = (rest.next()?, rest.next().unwrap_or_default());
    let with_the_talk = || {
        let asked = call.words().any(|word| {
            ["comments", "reviews", "body"]
                .iter()
                .any(|part| word.contains(part))
        });
        asked || call.has_letter('c')
    };
    let is_by_others_too = || {
        let mut parts = call.words().flat_map(|word| word.split([',', '=']));
        parts.any(|part| ["comments", "--comments", "reviews"].contains(&part))
    };
    let is_by_me = call.value_of(None, &["--author"]) == Some("@me") && !is_by_others_too();
    let is_whole = call.value_of(None, &["--json"]).is_none();
    let shows = match (what, how) {
        ("issue" | "pr" | "mr" | "search", _) if is_by_me => false,
        ("issue", "view") | ("search", "issues" | "prs") => true,
        ("pr" | "mr", "view") => is_whole || with_the_talk(),
        ("pr" | "mr", "diff") | ("release", "view") => true,
        ("run", "view") => call.has(&["--log", "--log-failed"]),
        ("ci" | "job" | "pipeline", "trace") => true,
        ("issue" | "pr" | "mr", "list" | "status") => with_the_talk(),
        ("api", _) => call
            .words()
            .any(|word| word == "graphql" || TALKS.iter().any(|talk| word.contains(talk))),
        _ => false,
    };
    shows.then_some(place)
}
