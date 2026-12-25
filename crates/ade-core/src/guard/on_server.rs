use super::docker::after;
use super::seen::only_looks;
use super::unwrapped::{begin, called};
use crate::shell_steps::{SUBSTITUTED, steps};
use crate::wish::Act;
use crate::wish::call::Call;

const VALUED: &str = "BbcDEeFIiJLlmOopPQRSWw";
const RUNS_HERE: [&str; 5] = [
    "proxycommand",
    "localcommand",
    "permitlocalcommand",
    "knownhostscommand",
    "match",
];
const VALUED_IN_SCP: [&str; 10] = ["-c", "-D", "-F", "-i", "-J", "-l", "-o", "-P", "-S", "-X"];
const VALUED_IN_RSYNC: [&str; 24] = [
    "-e",
    "--rsh",
    "-f",
    "--filter",
    "--exclude",
    "--include",
    "--exclude-from",
    "--include-from",
    "--files-from",
    "--rsync-path",
    "--password-file",
    "--log-file",
    "--backup-dir",
    "--partial-dir",
    "--compare-dest",
    "--link-dest",
    "-T",
    "--temp-dir",
    "--port",
    "--timeout",
    "--bwlimit",
    "--chmod",
    "--chown",
    "--max-size",
];
const SCHEMES: [&str; 4] = ["ssh://", "scp://", "sftp://", "rsync://"];
const RESTARTS: [&str; 4] = ["restart", "reload", "try-restart", "reload-or-restart"];
const LONGEST_NAME: usize = 40;

pub(crate) fn act(call: Call<'_>, given: &[String]) -> Option<Act> {
    match call.program {
        "ssh" => through_ssh(call, given),
        "scp" => copies(&call.without_values_of(&VALUED_IN_SCP)),
        "rsync" => {
            let named = call.without_values_of(&VALUED_IN_RSYNC);
            let takes_away = call.has(&["--remove-source-files"]);
            let is_from_there = named.iter().any(|path| host_in(path).is_some());
            match takes_away && is_from_there {
                true => Some(Act::DeleteOnAServer),
                false => copies(&named),
            }
        }
        "sftp" => call.rest().first().map(|_| Act::AnotherComputer),
        "gcloud" => through_gcloud(call),
        _ => None,
    }
}

#[derive(Default)]
struct Line<'a> {
    host: &'a str,
    command: String,
    runs_here: bool,
    reaches_nobody: bool,
}

fn line(all: &[String]) -> Option<Line<'_>> {
    let mut line = Line::default();
    let mut at = 0;
    while let Some(word) = all.get(at).map(String::as_str) {
        let Some(flags) = word.strip_prefix('-').filter(|flags| !flags.is_empty()) else {
            if !line.host.is_empty() {
                break;
            }
            line.host = word;
            at += 1;
            continue;
        };
        at += 1;
        let Some(valued) = flags.find(|letter: char| VALUED.contains(letter)) else {
            line.reaches_nobody |= flags.contains(['V', 'G']);
            continue;
        };
        let mut value = &flags[valued + 1..];
        if value.is_empty() {
            value = all.get(at).map_or("", String::as_str);
            at += 1;
        }
        match flags.chars().find(|letter| VALUED.contains(*letter)) {
            Some('o') => {
                let set = value.trim_start().to_lowercase();
                line.runs_here |= RUNS_HERE.iter().any(|name| set.starts_with(name));
            }
            Some('Q' | 'O') => line.reaches_nobody = true,
            _ => {}
        }
    }
    line.command = all.get(at..).unwrap_or_default().join(" ");
    (!line.host.is_empty()).then_some(line)
}

fn through_ssh(call: Call<'_>, given: &[String]) -> Option<Act> {
    let line = line(call.all)?;
    let only_greets = line.command.is_empty() && given.is_empty() && !line.runs_here;
    if only_greets && line.host.starts_with("git@") {
        return None;
    }
    let is_sure = given.is_empty() && !line.runs_here && !line.command.contains(SUBSTITUTED);
    if line.reaches_nobody || is_sure && only_looks(&line.command) {
        return None;
    }
    let host = named(host_of(line.host)).filter(|_| !line.command.is_empty() || !given.is_empty());
    let Some(host) = host else {
        return Some(Act::AnotherComputer);
    };
    Some(match restarted(&line.command) {
        Some(what) => Act::RestartOn(what, host),
        None => Act::RunOn(host),
    })
}

fn through_gcloud(call: Call<'_>) -> Option<Act> {
    let rest = call.without_values_of(&["--zone", "--project", "--command", "-c"]);
    let ["compute", "ssh", host, ..] = rest.as_slice() else {
        return None;
    };
    let command = call
        .value_of(None, &["--command", "-c"])
        .unwrap_or_default();
    if only_looks(command) {
        return None;
    }
    let host = named(host_of(host)).filter(|_| !command.is_empty());
    Some(host.map_or(Act::AnotherComputer, Act::RunOn))
}

fn host_of(address: &str) -> &str {
    let bare = SCHEMES
        .iter()
        .find_map(|scheme| address.strip_prefix(scheme));
    let bare = bare.unwrap_or(address);
    let bare = bare.split(['/', '?']).next().unwrap_or(bare);
    let bare = bare.rsplit('@').next().unwrap_or(bare);
    bare.split(':').next().unwrap_or(bare)
}

fn named(name: &str) -> Option<String> {
    let is_plain = |letter: char| letter.is_alphanumeric() || "._-@".contains(letter);
    let fits = !name.is_empty() && name.chars().count() <= LONGEST_NAME;
    (fits && name.chars().all(is_plain)).then(|| name.to_owned())
}

fn restarted(command: &str) -> Option<String> {
    let steps = steps(command)?;
    let [step] = steps.as_slice() else {
        return None;
    };
    let (program, all) = begin(&step.words).words.split_first()?;
    let call = Call {
        program: called(program),
        all,
    };
    let rest = call.rest();
    let unit = match (call.program, rest.as_slice()) {
        ("systemctl", [verb, unit]) if RESTARTS.contains(verb) => unit,
        ("service", [unit, verb]) if RESTARTS.contains(verb) => unit,
        ("docker" | "supervisorctl" | "pm2", ["restart", unit]) => unit,
        ("docker", ["compose", "restart", unit]) => unit,
        _ => return None,
    };
    named(unit.trim_end_matches(".service"))
}

fn host_in(path: &str) -> Option<&str> {
    if SCHEMES.iter().any(|scheme| path.starts_with(scheme)) {
        return Some(host_of(path));
    }
    let (host, _) = path.split_once(':')?;
    (!host.is_empty() && !host.contains('/')).then(|| host_of(host))
}

fn copies(named_there: &[&str]) -> Option<Act> {
    let host = host_in(named_there.last()?)?;
    Some(named(host).map_or(Act::AnotherComputer, Act::CopyTo))
}

pub(super) fn first_after<'a>(call: Call<'a>, valued: &[&str]) -> &'a str {
    after(call, valued).map_or("", |call| call.program)
}
