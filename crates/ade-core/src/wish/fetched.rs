use super::call::Call;
use super::step::{Reading, begins, is_a_setting, known_place};
use super::things::PLAIN;
use crate::shell;

const BEFORE_THE_VERB: [&str; 7] = [
    "--filter",
    "-F",
    "--prefix",
    "--workspace",
    "-w",
    "--cwd",
    "--dir",
];
const PLAIN_TOO: [&str; 4] = [
    "--ignore-scripts",
    "--frozen-lockfile",
    "--prefer-offline",
    "--immutable",
];
const PLAIN_FOR_ONCE: [&str; 6] = ["-y", "--yes", "-q", "--quiet", "--silent", "--bun"];
const ONLY_SHOWS: [&str; 5] = ["echo", "head", "tail", "pwd", "true"];
const LISTING: [&str; 4] = ["-r", "--requirement", "-e", "--editable"];
const PACKED: [&str; 6] = [".tgz", ".tar.gz", ".tar", ".whl", ".zip", ".gem"];
const LONGEST_NAME: usize = 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fetched {
    IntoProject(Vec<String>),
    OntoMac(Vec<String>),
    ForPython(Vec<String>),
    Listed,
    RunOnce(String),
}

impl Fetched {
    fn joined(self, next: Self) -> Option<Self> {
        match (self, next) {
            (Self::IntoProject(all), Self::IntoProject(more)) => {
                Some(Self::IntoProject(both(all, more)))
            }
            (Self::OntoMac(all), Self::OntoMac(more)) => Some(Self::OntoMac(both(all, more))),
            (Self::ForPython(all), Self::ForPython(more)) => Some(Self::ForPython(both(all, more))),
            (Self::Listed, Self::Listed) => Some(Self::Listed),
            _ => None,
        }
    }
}

fn both(mut all: Vec<String>, more: Vec<String>) -> Vec<String> {
    for name in more {
        if !all.contains(&name) {
            all.push(name);
        }
    }
    all
}

enum Step {
    Looks,
    Unreadable,
    Fetches(Fetched),
}

#[derive(Clone, Copy)]
enum Spelled {
    Node,
    Python,
    Versioned,
    Whole,
}

pub fn fetched(command: &str) -> Option<Fetched> {
    let script = shell::with_groups(command)?;
    let mut all: Option<Fetched> = None;
    for step in script.iter().flat_map(|part| &part.steps) {
        let one = match read(step) {
            Step::Looks => continue,
            Step::Unreadable => return None,
            Step::Fetches(one) => one,
        };
        all = Some(match all {
            None => one,
            Some(known) => known.joined(one)?,
        });
    }
    all
}

fn is_plain_value(word: &str) -> bool {
    !word.is_empty() && !word.contains(['{', '}', '*', '?', '[', ']', '$', '`', '\\'])
}

fn is_inside(place: &str) -> bool {
    let leads_out = place.starts_with(['/', '~', '-']) || place.contains(':');
    is_plain_value(place) && !leads_out && place.split('/').all(|part| part != "..")
}

fn runs_pip_module(call: Call<'_>) -> bool {
    let Some(at) = call.all.iter().position(|word| word == "-m") else {
        return false;
    };
    if call.all.get(at + 1).map(String::as_str) != Some("pip") {
        return false;
    }
    let before = &call.all[..at];
    let after = &call.all[at + 2..];
    let Some(install) = after.iter().position(|word| word == "install") else {
        return false;
    };
    before.iter().all(|word| word.starts_with('-'))
        && after[..install].iter().all(|word| word.starts_with('-'))
        && !after.iter().any(|word| word == "-m")
}

fn has_brace(words: &[String]) -> bool {
    words.iter().any(|word| word.contains(['{', '}']))
}

fn has_plain_values_before_verb(call: Call<'_>) -> bool {
    let mut words = call.all.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if let Some((flag, value)) = word.split_once('=') {
            if BEFORE_THE_VERB.contains(&flag) && !is_plain_value(value) {
                return false;
            }
        } else if BEFORE_THE_VERB.contains(&word) && !words.next().is_some_and(is_plain_value) {
            return false;
        }
    }
    true
}

fn only_shows(step: &shell::Step) -> bool {
    let is_said = |word: &String| !word.contains(['$', '`', '{', '}']);
    let is_plain = !step.writes && !step.is_open && step.words.iter().all(is_said);
    let is_quiet = match step.words.split_first() {
        Some((program, rest)) if program == "cd" => {
            matches!(rest, [place] if is_inside(place))
        }
        Some((program, _)) => ONLY_SHOWS.contains(&program.as_str()),
        None => false,
    };
    is_plain && is_quiet
}

fn read(step: &shell::Step) -> Step {
    if only_shows(step) {
        return Step::Looks;
    }
    let words = &step.words;
    if has_brace(words) {
        return Step::Unreadable;
    }
    let begun = begins(words, &mut Reading::default());
    let is_steered = words[..begun].iter().any(|word| is_a_setting(word));
    let Some(program) = words.get(begun) else {
        return Step::Unreadable;
    };
    let call = Call {
        program: known_place(program),
        all: &words[begun + 1..],
    };
    if !has_plain_values_before_verb(call) {
        return Step::Unreadable;
    }
    let rest = call.without_values_of(&BEFORE_THE_VERB);
    let first = rest.first().copied().unwrap_or_default();
    let second = rest.get(1).copied().unwrap_or_default();
    let found = match (call.program, first, second) {
        ("npm" | "pnpm" | "yarn" | "bun", ..) => node(call, first, second),
        ("npx" | "bunx" | "uvx", ..) => once(call, 0),
        ("pip" | "pip3", "install", _) => python(call),
        ("python" | "python3", "pip", "install") if runs_pip_module(call) => python(call),
        ("uv", "pip", "install") => python(call),
        ("uv", "add", _) => into_project(call, "add", Spelled::Python),
        ("uv", "tool", "install") => onto_mac(call, "install", Spelled::Python),
        ("uv", "sync", _) => listed(call),
        ("pipx", "install", _) => onto_mac(call, "install", Spelled::Python),
        ("cargo", "add", _) => into_project(call, "add", Spelled::Versioned),
        ("cargo", "install", _) => onto_mac(call, "install", Spelled::Versioned),
        ("go", "get", _) => into_project(call, "get", Spelled::Versioned),
        ("go", "install", _) => onto_mac(call, "install", Spelled::Versioned),
        ("brew", "install", _) => onto_mac(call, "install", Spelled::Whole),
        ("gem", "install", _) => onto_mac(call, "install", Spelled::Whole),
        ("bundle" | "pod", "install", _) => listed(call),
        _ => Step::Unreadable,
    };
    match is_steered || step.writes || step.is_open {
        true => Step::Unreadable,
        false => found,
    }
}

fn takes_a_value(program: &str, flag: &str) -> bool {
    match program {
        "npm" => matches!(flag, "-w" | "--workspace"),
        "pnpm" | "bun" => flag == "--filter",
        "cargo" => matches!(
            flag,
            "--features" | "-F" | "--rename" | "--version" | "--profile" | "-p"
        ),
        _ => false,
    }
}

fn understands(program: &str, flag: &str) -> bool {
    let is_python = matches!(
        program,
        "pip" | "pip3" | "python" | "python3" | "uv" | "pipx"
    );
    if let Some((name, value)) = flag.split_once('=') {
        if !is_plain_value(value) {
            return false;
        }
        let is_of_npm = program == "npm" && matches!(name, "--omit" | "--include" | "--loglevel");
        let is_global = program == "npm" && name == "--location" && value == "global";
        return is_of_npm || is_global || takes_a_value(program, name);
    }
    let is_plain = PLAIN.contains(&flag) || PLAIN_TOO.contains(&flag);
    let finds_elsewhere = is_python && flag == "-f";
    is_plain && !finds_elsewhere
        || takes_a_value(program, flag)
        || is_python && (LISTING.contains(&flag) || flag == "-m")
}

fn understands_all<'a>(program: &str, words: impl Iterator<Item = &'a str>) -> bool {
    let mut flags = words.filter(|word| word.starts_with('-'));
    flags.all(|flag| understands(program, flag))
}

fn listed(call: Call<'_>) -> Step {
    match understands_all(call.program, call.words()) {
        true => Step::Fetches(Fetched::Listed),
        false => Step::Unreadable,
    }
}

fn node(call: Call<'_>, first: &str, second: &str) -> Step {
    let is_global = call.has(&["-g", "--global", "--location"]);
    match (first, second) {
        ("global", "add") => onto_mac(call, "add", Spelled::Node),
        ("dlx" | "exec" | "x", _) => once(call, 1),
        ("ci", _) => listed(call),
        ("", _) if call.program == "yarn" && call.all.is_empty() => listed(call),
        ("install" | "i", "") => listed(call),
        ("install" | "i" | "add", _) if is_global => onto_mac(call, first, Spelled::Node),
        ("install" | "i" | "add", _) => into_project(call, first, Spelled::Node),
        _ => Step::Unreadable,
    }
}

fn once(call: Call<'_>, skipped: usize) -> Step {
    let own: Vec<&str> = match skipped {
        0 => {
            let flags = call.words().take_while(|word| word.starts_with('-'));
            let named = call.rest().first().copied();
            flags.chain(named).collect()
        }
        _ => call.words().take_while(|word| *word != "--").collect(),
    };
    let mut flags = own.iter().filter(|word| word.starts_with('-'));
    let is_understood = flags.all(|flag| PLAIN_FOR_ONCE.contains(flag));
    let mut words = own.iter().filter(|word| !word.starts_with('-'));
    let named = words.nth(skipped).copied();
    match named.and_then(|word| name_of(word, Spelled::Node)) {
        Some(name) if is_understood => Step::Fetches(Fetched::RunOnce(name)),
        _ => Step::Unreadable,
    }
}

fn python(call: Call<'_>) -> Step {
    let lists = call.has(&LISTING);
    match named(call, "install", Spelled::Python) {
        Some(names) if lists && names.iter().all(|name| name == ".") => {
            Step::Fetches(Fetched::Listed)
        }
        Some(names) if !lists && names == ["."] => Step::Fetches(Fetched::Listed),
        Some(names) if !lists && !names.is_empty() && !names.iter().any(|name| name == ".") => {
            Step::Fetches(Fetched::ForPython(names))
        }
        _ => Step::Unreadable,
    }
}

fn into_project(call: Call<'_>, verb: &str, spelled: Spelled) -> Step {
    match named(call, verb, spelled) {
        Some(names) if !names.is_empty() => Step::Fetches(Fetched::IntoProject(names)),
        _ => Step::Unreadable,
    }
}

fn onto_mac(call: Call<'_>, verb: &str, spelled: Spelled) -> Step {
    match named(call, verb, spelled) {
        Some(names) if !names.is_empty() => Step::Fetches(Fetched::OntoMac(names)),
        _ => Step::Unreadable,
    }
}

fn named(call: Call<'_>, verb: &str, spelled: Spelled) -> Option<Vec<String>> {
    if !understands_all(call.program, call.words()) {
        return None;
    }
    let after = call.words().position(|word| word == verb)? + 1;
    let mut words = call.words().skip(after);
    let mut names = Vec::new();
    while let Some(word) = words.next() {
        if !word.starts_with('-') {
            names.push(name_of(word, spelled)?);
        } else if LISTING.contains(&word) {
            words.next().filter(|place| is_inside(place))?;
        } else if takes_a_value(call.program, word) {
            words.next().filter(|value| is_plain_value(value))?;
        }
    }
    Some(names)
}

fn is_packed(word: &str) -> bool {
    PACKED.iter().any(|ending| word.ends_with(ending))
}

fn is_a_version(rest: &str) -> bool {
    let leads_away =
        |sign: char| matches!(sign, ':' | '/' | '\\') || sign.is_whitespace() || sign.is_control();
    !rest.contains(leads_away) && !is_packed(rest)
}

fn name_of(word: &str, spelled: Spelled) -> Option<String> {
    if word == "." {
        return matches!(spelled, Spelled::Python).then(|| word.to_owned());
    }
    let scope = usize::from(matches!(spelled, Spelled::Node) && word.starts_with('@'));
    let cut = match spelled {
        Spelled::Node | Spelled::Versioned => word.get(scope..)?.find('@').map(|at| at + scope),
        Spelled::Python => word.find(['=', '<', '>', '!', '~', '[', ';', ' ', '@']),
        Spelled::Whole => None,
    };
    let (name, rest) = word.split_at(cut.unwrap_or(word.len()));
    let slashes = name.matches('/').count();
    let is_one_place = match spelled {
        Spelled::Node => slashes == scope,
        Spelled::Python => slashes == 0,
        Spelled::Versioned | Spelled::Whole => true,
    };
    let is_plain = |sign: char| sign.is_ascii_alphanumeric() || "._-/+@".contains(sign);
    let is_a_path = name.starts_with(['.', '/', '~', '-']) || is_packed(name);
    let is_a_name = !name.is_empty() && name.len() <= LONGEST_NAME && name.chars().all(is_plain);
    (is_a_name && !is_a_path && is_one_place && is_a_version(rest)).then(|| name.to_owned())
}
