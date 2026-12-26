use super::call::Call;
use super::step::{Reading, begins, known_place};
use super::things::{PLAIN, VALUED};
use crate::shell;

const ELSEWHERE: [&str; 5] = ["--git", "--path", "--root", "--prefix", "--directory"];
const BEFORE_THE_VERB: [&str; 7] = [
    "--filter",
    "-F",
    "--prefix",
    "--workspace",
    "-w",
    "--cwd",
    "--dir",
];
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
    Other,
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
        let one = match read(&step.words) {
            Step::Other => continue,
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

fn read(words: &[String]) -> Step {
    let begun = begins(words, &mut Reading::default());
    let Some(program) = words.get(begun) else {
        return Step::Other;
    };
    let call = Call {
        program: known_place(program),
        all: &words[begun + 1..],
    };
    let rest = call.without_values_of(&BEFORE_THE_VERB);
    let first = rest.first().copied().unwrap_or_default();
    let second = rest.get(1).copied().unwrap_or_default();
    match (call.program, first, second) {
        ("npm" | "pnpm" | "yarn" | "bun", ..) => node(call, first, second),
        ("npx" | "bunx" | "uvx", ..) => once(call, 0),
        ("pip" | "pip3", "install", _) => python(call),
        ("python" | "python3", "pip", "install") if call.has(&["-m"]) => python(call),
        ("uv", "pip", "install") => python(call),
        ("uv", "add", _) => into_project(call, "add", Spelled::Python),
        ("uv", "tool", "install") => onto_mac(call, "install", Spelled::Python),
        ("uv", "sync", _) => Step::Fetches(Fetched::Listed),
        ("pipx", "install", _) => onto_mac(call, "install", Spelled::Python),
        ("cargo", "add", _) => into_project(call, "add", Spelled::Versioned),
        ("cargo", "install", _) => onto_mac(call, "install", Spelled::Versioned),
        ("go", "get", _) => into_project(call, "get", Spelled::Versioned),
        ("go", "install", _) => onto_mac(call, "install", Spelled::Versioned),
        ("brew", "install", _) => onto_mac(call, "install", Spelled::Whole),
        ("gem", "install", _) => onto_mac(call, "install", Spelled::Whole),
        ("bundle" | "pod", "install", _) => Step::Fetches(Fetched::Listed),
        _ => Step::Other,
    }
}

fn node(call: Call<'_>, first: &str, second: &str) -> Step {
    let is_global = call.has(&["-g", "--global", "--location"]);
    match (first, second) {
        ("global", "add") => onto_mac(call, "add", Spelled::Node),
        ("dlx" | "exec" | "x", _) => once(call, 1),
        ("ci", _) => Step::Fetches(Fetched::Listed),
        ("", _) if call.program == "yarn" && call.all.is_empty() => Step::Fetches(Fetched::Listed),
        ("install" | "i" | "add", "") if first != "add" => Step::Fetches(Fetched::Listed),
        ("install" | "i" | "add", _) if is_global => onto_mac(call, first, Spelled::Node),
        ("install" | "i" | "add", _) => into_project(call, first, Spelled::Node),
        _ => Step::Other,
    }
}

fn once(call: Call<'_>, skipped: usize) -> Step {
    let takes_another = call.has(&["--package", "--call"]);
    let takes_another = takes_another || call.has_letter('p') || call.has_letter('c');
    let named = call.rest().get(skipped).copied();
    match named.and_then(|word| name_of(word, Spelled::Node)) {
        Some(name) if !takes_another => Step::Fetches(Fetched::RunOnce(name)),
        _ => Step::Unreadable,
    }
}

fn python(call: Call<'_>) -> Step {
    if call.has(&["-r", "--requirement", "-e", "--editable"]) {
        return Step::Fetches(Fetched::Listed);
    }
    match named(call, "install", Spelled::Python) {
        Some(names) if names == ["."] => Step::Fetches(Fetched::Listed),
        Some(names) if !names.is_empty() => Step::Fetches(Fetched::ForPython(names)),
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
    let after = call.words().position(|word| word == verb)? + 1;
    let mut words = call.words().skip(after).peekable();
    let mut names = Vec::new();
    while let Some(word) = words.next() {
        if !word.starts_with('-') {
            if word == "." {
                names.push(word.to_owned());
            } else {
                names.push(name_of(word, spelled)?);
            }
            continue;
        }
        if word.contains('=') || PLAIN.contains(&word) {
            continue;
        }
        if ELSEWHERE.contains(&word) {
            return None;
        }
        if VALUED.contains(&word) {
            words.next();
        } else if words.peek().is_some_and(|next| !next.starts_with('-')) {
            return None;
        }
    }
    Some(names)
}

fn name_of(word: &str, spelled: Spelled) -> Option<String> {
    let cut = |signs: &[char]| {
        let skipped = usize::from(word.starts_with('@'));
        let at = word[skipped..].find(signs);
        at.map_or(word, |at| &word[..at + skipped])
    };
    let name = match spelled {
        Spelled::Node | Spelled::Versioned => cut(&['@']),
        Spelled::Python => cut(&['=', '<', '>', '!', '~', '[', ';', ' ', '@']),
        Spelled::Whole => word,
    };
    let is_a_path = name.starts_with(['.', '/', '~', '-']);
    let is_unsaid = name.contains(['$', '`', '*', '?', ':']);
    let is_a_name = !name.is_empty() && name.chars().count() <= LONGEST_NAME;
    (is_a_name && !is_a_path && !is_unsaid).then(|| name.to_owned())
}
