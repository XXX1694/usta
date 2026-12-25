use super::act::Act;
use super::call::{Call, Ground, may_hold_a_password};
use super::files;
use super::git;
use super::servers;
use super::tools;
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
const STEERS_TO: [&str; 4] = ["_WRAPPER", "_RUNNER", "_LINKER", "_ASKPASS"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Found {
    Does(Act),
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
}

fn steers(setting: &str) -> bool {
    let name = setting.split_once('=').map_or(setting, |(name, _)| name);
    let name = name.trim_end_matches('+').to_uppercase();
    STEERS.contains(&name.as_str())
        || STEERS_AS.iter().any(|start| name.starts_with(start))
        || STEERS_TO.iter().any(|end| name.ends_with(end))
}

fn is_a_setting(word: &str) -> bool {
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

fn begins(words: &[String], reading: &mut Reading) -> usize {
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

fn does(call: Call<'_>, ground: Ground<'_>, reading: &mut Reading) -> Found {
    if let Some(quiet) = quiet(call, reading) {
        return quiet;
    }
    let known = files::act(call, ground)
        .or_else(|| git::act(call))
        .or_else(|| tools::act(call))
        .or_else(|| servers::act(call));
    if call.program == "rm" {
        let is_unsaid = |word: &&str| word.contains('$') && !word.starts_with("$HOME");
        reading.is_vague |= call.rest().iter().any(is_unsaid);
    }
    known.unwrap_or(Found::Unknown)
}

fn reaches_out(act: &Act, call: Call<'_>, step: &Step, ground: Ground<'_>) -> bool {
    let rest = call.rest();
    let named: Vec<&str> = match act {
        Act::CopyFiles | Act::MoveFiles | Act::LinkFile => {
            rest.last().copied().into_iter().collect()
        }
        Act::ChangeFiles => rest,
        Act::Download => files::saved_as(call).into_iter().collect(),
        _ => Vec::new(),
    };
    let into = step.into.iter().map(String::as_str);
    named
        .into_iter()
        .chain(into)
        .any(|path| ground.is_outside(path))
}

fn hides_a_password(act: &Act) -> bool {
    matches!(
        act,
        Act::ReadFiles | Act::SearchFiles | Act::CopyFiles | Act::ReadGit
    )
}

pub(super) fn read(step: &Step, ground: Ground<'_>) -> Reading {
    let mut reading = Reading::default();
    let begun = begins(&step.words, &mut reading);
    let Some(program) = step.words.get(begun) else {
        if step.writes {
            reading.acts.push(written(step, ground));
        }
        return reading;
    };
    let program = known_place(program);
    let call = Call {
        program,
        all: &step.words[begun + 1..],
    };
    let found = match program {
        _ if OPENS_A_BLOCK.contains(&program) || program.contains('$') => Found::Unknown,
        _ if program.contains('/') => name_of(program).map(Act::ScriptFile).into(),
        _ => does(call, ground, &mut reading),
    };
    match found {
        Found::Does(act) => {
            let is_quiet = act.only_looks();
            let act = match act {
                act if hides_a_password(&act)
                    && call.all.iter().any(|it| may_hold_a_password(it)) =>
                {
                    Act::ReadSecrets
                }
                act => act,
            };
            let reaches_out = reaches_out(&act, call, step, ground);
            match (&act, step.writes) {
                (Act::ReadSecrets, _) if reaches_out => {
                    reading.acts.extend([act, Act::ChangeFilesOutside]);
                }
                (Act::ReadSecrets, _) => reading.acts.push(act),
                (_, true) if is_quiet => reading.acts.push(written(step, ground)),
                (
                    Act::CopyFiles
                    | Act::MoveFiles
                    | Act::LinkFile
                    | Act::ChangeFiles
                    | Act::Download,
                    _,
                ) if reaches_out => reading.acts.push(Act::ChangeFilesOutside),
                _ if reaches_out => reading.acts.extend([act, Act::ChangeFilesOutside]),
                _ => reading.acts.push(act),
            }
        }
        Found::Nothing if step.writes => reading.acts.push(written(step, ground)),
        Found::Nothing => {}
        Found::Unknown => {
            reading.is_unknown = true;
            if step.into.iter().any(|path| ground.is_outside(path)) {
                reading.acts.push(Act::ChangeFilesOutside);
            }
        }
    }
    reading
}

fn written(step: &Step, ground: Ground<'_>) -> Act {
    match step.into.iter().any(|path| ground.is_outside(path)) {
        true => Act::ChangeFilesOutside,
        false => Act::ChangeFiles,
    }
}

pub(super) fn known_place(program: &str) -> &str {
    let mut places = KNOWN_PLACES.iter();
    let named = places.find_map(|place| program.strip_prefix(place));
    named
        .filter(|name| !name.is_empty() && !name.contains('/'))
        .unwrap_or(program)
}
