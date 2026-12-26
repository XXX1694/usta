use super::act::{Act, Weight};
use super::call::Call;
use super::databases;
use super::doubts::{self, Reach};
use super::files;
use super::git;
use super::ground::Ground;
use super::servers;
use super::things::Things;
use super::tools::{self, Inner};
use crate::private::may_hold_a_secret;
use crate::shell::Step;

const KNOWN_PLACES: [&str; 4] = [
    "/bin/",
    "/usr/bin/",
    "/usr/local/bin/",
    "/opt/homebrew/bin/",
];
const LEADS_ON: [&str; 8] = [
    "do", "then", "else", "time", "nohup", "command", "builtin", "!",
];
const OPENS_A_BLOCK: [&str; 7] = ["while", "if", "case", "until", "select", "function", "elif"];
const QUIET: [&str; 35] = [
    "cd", "pushd", "popd", "echo", "printf", "true", "false", ":", "pwd", "which", "type", "sleep",
    "date", "test", "[", "[[", "exit", "break", "continue", "unset", "wait", "basename", "dirname",
    "realpath", "readlink", "uname", "whoami", "hostname", "id", "ps", "seq", "for", "done", "fi",
    "esac",
];
const SETS_A_NAME: [&str; 4] = ["export", "declare", "typeset", "readonly"];
const STEERS: [&str; 22] = [
    "PATH",
    "IFS",
    "ENV",
    "BASH_ENV",
    "SHELL",
    "HOME",
    "ZDOTDIR",
    "NODE_OPTIONS",
    "PYTHONPATH",
    "PYTHONHOME",
    "PYTHONSTARTUP",
    "RUBYOPT",
    "RUBYLIB",
    "MAKEFLAGS",
    "JAVA_TOOL_OPTIONS",
    "PAGER",
    "EDITOR",
    "VISUAL",
    "BROWSER",
    "LESSOPEN",
    "LESSCLOSE",
    "MANPAGER",
];
const STEERS_AS: [&str; 7] = [
    "LD_",
    "DYLD_",
    "GIT_",
    "NPM_CONFIG_",
    "PIP_",
    "PERL5",
    "RUSTC",
];
const LONGEST_NAME: usize = 40;
const NOWHERE: &str = "/dev/null";
const NAMES_A_PATTERN: [&str; 6] = [
    "--exclude",
    "--include",
    "--filter",
    "--exclude-from",
    "--include-from",
    "--files-from",
];
const STEERS_TO: [&str; 4] = ["_WRAPPER", "_RUNNER", "_LINKER", "_ASKPASS"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Found {
    Does(Act),
    Doubts(Act),
    Nothing,
    Unknown,
}

impl From<Option<Act>> for Found {
    fn from(act: Option<Act>) -> Self {
        act.map_or(Found::Unknown, Found::Does)
    }
}

#[derive(Debug, Default)]
pub(super) struct Reading {
    pub(super) acts: Vec<Act>,
    pub(super) is_unknown: bool,
    pub(super) as_admin: bool,
    pub(super) is_vague: bool,
    pub(super) steers: bool,
    pub(super) things: Things,
    pub(super) brings_scripts: bool,
}

pub(super) fn steers(setting: &str) -> bool {
    let name = setting.split_once('=').map_or(setting, |(name, _)| name);
    let name = name.trim_end_matches('+').to_uppercase();
    STEERS.contains(&name.as_str())
        || STEERS_AS.iter().any(|start| name.starts_with(start))
        || STEERS_TO.iter().any(|end| name.ends_with(end))
}

pub(super) fn is_a_setting(word: &str) -> bool {
    let Some((name, _)) = word.split_once('=') else {
        return false;
    };
    let name = name.trim_end_matches('+');
    let is_named = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    !name.is_empty() && name.chars().all(is_named)
}

fn is_a_time(word: &str) -> bool {
    let number = word.trim_end_matches(['s', 'm', 'h', 'd']);
    !number.is_empty() && number.chars().all(|it| it.is_ascii_digit() || it == '.')
}

pub(super) fn name_of(word: &str) -> Option<String> {
    let name = word.rsplit('/').next().unwrap_or(word);
    let is_plain = |letter: char| letter.is_alphanumeric() || "._-:+@".contains(letter);
    let fits = !name.is_empty() && name.chars().count() <= LONGEST_NAME;
    (fits && name.chars().all(is_plain)).then(|| name.to_owned())
}

pub(super) fn begins(words: &[String], reading: &mut Reading) -> usize {
    let mut at = 0;
    while let Some(word) = words.get(at).map(String::as_str) {
        let next = words.get(at + 1).map(String::as_str);
        match word {
            _ if is_a_setting(word) => reading.steers |= steers(word),
            _ if LEADS_ON.contains(&word) => {}
            "env" if next.is_some_and(|next| !next.starts_with('-')) => {}
            "sudo" => reading.as_admin = true,
            "timeout" if next.is_some_and(is_a_time) => at += 1,
            _ => break,
        }
        at += 1;
    }
    at
}

fn quiet(call: Call<'_>, reading: &mut Reading) -> Option<Found> {
    match call.program {
        program if QUIET.contains(&program) => Some(Found::Nothing),
        "set" => {
            let only_switches = call.all.iter().enumerate().all(|(at, word)| {
                let follows = at > 0 && call.all[at - 1].ends_with('o');
                word != "--" && word.starts_with(['-', '+']) || follows
            });
            Some(match only_switches && !call.all.is_empty() {
                true => Found::Nothing,
                false => Found::Unknown,
            })
        }
        program if SETS_A_NAME.contains(&program) => {
            reading.steers |= call.rest().iter().any(|word| steers(word));
            Some(Found::Nothing)
        }
        _ => None,
    }
}

fn does(call: Call<'_>, step: &Step, ground: &Ground, reading: &mut Reading) -> Found {
    if let Some(quiet) = quiet(call, reading) {
        return quiet;
    }
    match tools::runs_inside(call) {
        Some(Inner::Known(inner)) => return does(inner, step, ground, reading),
        Some(Inner::Any(inner)) => {
            return match does(inner, step, ground, reading) {
                Found::Unknown => Found::Doubts(Act::DownloadAndRun),
                found => found,
            };
        }
        None => {}
    }
    let known = files::act(call, ground)
        .or_else(|| git::act(call))
        .or_else(|| databases::act(call, step.reads_a_file))
        .or_else(|| tools::act(call))
        .or_else(|| servers::act(call));
    let known = known.unwrap_or(Found::Unknown);
    if let Found::Does(act) | Found::Doubts(act) = &known {
        reading.things = Things::of(act, call);
        reading.brings_scripts = tools::brings_scripts(act, call);
    }
    known
}

fn into_a_folder<'a>(call: Call<'a>) -> Option<&'a str> {
    let is_a_copy = matches!(call.program, "cp" | "mv" | "ln" | "install");
    call.value_of(Some('t'), &["--target-directory"])
        .filter(|_| is_a_copy)
}

fn reaches_out(act: &Act, call: Call<'_>, ground: &Ground) -> bool {
    let named: Vec<&str> = match act {
        Act::CopyFiles if call.program == "rsync" => call
            .without_values_of(&NAMES_A_PATTERN)
            .last()
            .copied()
            .into_iter()
            .collect(),
        Act::CopyFiles | Act::LinkFile => call
            .rest()
            .last()
            .copied()
            .into_iter()
            .chain(into_a_folder(call))
            .collect(),
        Act::MoveFiles | Act::ChangeFiles | Act::CreateFolder | Act::ChangeRights => call.rest(),
        Act::Download => files::saved_as(call).into_iter().collect(),
        Act::FetchCommits => call.rest().get(2).copied().into_iter().collect(),
        Act::StartContainers => servers::mounts(call).collect(),
        _ => return doubts::reach(call, ground) == Reach::Writes && writes_by_a_flag(act),
    };
    named.into_iter().any(|path| ground.is_outside(path))
}

fn writes_by_a_flag(act: &Act) -> bool {
    act.weight() == Weight::Usual && !act.only_looks()
}

fn knows_its_paths(act: &Act) -> bool {
    let has_a_rule = matches!(
        act,
        Act::CopyFiles
            | Act::MoveFiles
            | Act::LinkFile
            | Act::ChangeFiles
            | Act::CreateFolder
            | Act::FetchCommits
            | Act::StartContainers
            | Act::OpenThing
            | Act::Download
            | Act::ReadGithub
            | Act::ScriptFile(_)
    );
    has_a_rule || act.only_looks() || act.weight() > Weight::Usual
}

fn is_doubtful(act: &Act, call: Call<'_>, step: &Step, ground: &Ground) -> bool {
    let is_about_deleting = matches!(call.program, "rm" | "unlink" | "rmdir");
    let is_strange = !knows_its_paths(act) && doubts::reach(call, ground) == Reach::Unsaid;
    let plants = step.into.iter().any(|path| doubts::holds_hooks(path))
        || matches!(
            act,
            Act::ChangeFiles | Act::CopyFiles | Act::MoveFiles | Act::LinkFile
        ) && call.words().any(doubts::holds_hooks);
    step.is_open && !is_about_deleting || plants || is_strange || doubts::runs_another(call, ground)
}

fn hides_a_password(act: &Act) -> bool {
    matches!(
        act,
        Act::ReadFiles | Act::SearchFiles | Act::CopyFiles | Act::ReadGit
    )
}

fn reads_a_password(act: &Act, call: Call<'_>) -> bool {
    let into = into_a_folder(call);
    let last = call.rest().last().copied().filter(|_| into.is_none());
    let is_a_source = |word: &&str| *act != Act::CopyFiles || Some(*word) != into.or(last);
    let mut read = call.words().filter(is_a_source);
    hides_a_password(act) && read.any(may_hold_a_secret)
}

fn named(found: Found, call: Call<'_>, step: &Step, ground: &Ground) -> Found {
    let (act, is_sure) = match found {
        Found::Does(act) => (act, true),
        Found::Doubts(act) => (act, false),
        other => return other,
    };
    let is_sure = is_sure && !is_doubtful(&act, call, step, ground);
    let act = match act {
        act if reads_a_password(&act, call) => Act::ReadSecrets,
        Act::Download if step.is_open && doubts::tells_a_variable(call) => Act::SendData,
        act => act,
    };
    match is_sure {
        true => Found::Does(act),
        false => Found::Doubts(act),
    }
}

fn is_about_the_outside(act: &Act) -> bool {
    matches!(act, Act::ChangeFilesOutside | Act::AddToFilesOutside)
}

fn is_emptied(program: &str, call: Call<'_>, step: &Step) -> bool {
    let from_nowhere = program == "cat" && call.all.iter().all(|word| word == NOWHERE);
    step.empties && (matches!(program, ":" | "true") || from_nowhere)
}

pub(super) fn read(step: &Step, ground: &Ground) -> Reading {
    let mut reading = Reading::default();
    let begun = begins(&step.words, &mut reading);
    let into_the_outside = step.into.iter().any(|path| ground.is_outside(path));
    let written = match (into_the_outside, step.adds && !step.empties) {
        (true, true) => Act::AddToFilesOutside,
        (true, false) => Act::ChangeFilesOutside,
        _ => Act::ChangeFiles,
    };
    let Some(program) = step.words.get(begun) else {
        if step.writes {
            reading.is_unknown |= step.is_open;
            reading.acts.extend(step.empties.then_some(Act::EmptyFiles));
            reading
                .acts
                .extend((into_the_outside || !step.empties).then_some(written));
        }
        return reading;
    };
    let program = known_place(program);
    let call = Call {
        program,
        all: &step.words[begun + 1..],
    };
    if is_emptied(program, call, step) {
        reading.is_unknown |= step.is_open;
        reading.acts.push(Act::EmptyFiles);
        reading.acts.extend(into_the_outside.then_some(written));
        return reading;
    }
    let found = match program {
        _ if OPENS_A_BLOCK.contains(&program) || program.contains('$') => Found::Unknown,
        _ if program.contains('/') => name_of(program).map(Act::ScriptFile).into(),
        _ => does(call, step, ground, &mut reading),
    };
    reading.is_vague |= matches!(program, "rm" | "unlink" | "rmdir") && step.is_open;
    let reaches_out = into_the_outside
        || matches!(&found, Found::Does(act) | Found::Doubts(act) if reaches_out(act, call, ground));
    let found = named(found, call, step, ground);
    let act = match found {
        Found::Does(act) => Some(act),
        Found::Doubts(act) => {
            reading.is_unknown = true;
            let is_told = |act: &Act| act.weight() > Weight::Usual || *act == Act::Download;
            Some(act).filter(is_told)
        }
        Found::Nothing if step.writes => {
            reading.is_unknown |= step.is_open && step.into.iter().any(|path| path.contains('$'));
            reading.is_unknown |= step.into.iter().any(|path| doubts::holds_hooks(path));
            (!reading.is_unknown || into_the_outside).then(|| written.clone())
        }
        Found::Nothing => None,
        Found::Unknown => {
            reading.is_unknown = true;
            None
        }
    };
    let act = act.map(|act| match act {
        act if act.only_looks() && step.writes => written.clone(),
        Act::CopyFiles
        | Act::MoveFiles
        | Act::LinkFile
        | Act::ChangeFiles
        | Act::CreateFolder
        | Act::Download
            if reaches_out =>
        {
            Act::ChangeFilesOutside
        }
        act => act,
    });
    reading.acts.extend(act);
    if reaches_out && !reading.acts.iter().any(is_about_the_outside) {
        reading.acts.push(match into_the_outside {
            true => written,
            false => Act::ChangeFilesOutside,
        });
    }
    reading
}

pub(super) fn known_place(program: &str) -> &str {
    let mut places = KNOWN_PLACES.iter();
    let named = places.find_map(|place| program.strip_prefix(place));
    named
        .filter(|name| !name.is_empty() && !name.contains('/'))
        .unwrap_or(program)
}
