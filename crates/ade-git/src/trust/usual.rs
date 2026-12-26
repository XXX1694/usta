use std::fmt;
use std::path::Path;

use super::Place;

const PLACES_OF_PROGRAMS: [&str; 5] = [
    "/bin",
    "/usr/bin",
    "/usr/local/bin",
    "/opt/homebrew/bin",
    "/opt/local/bin",
];
const FILTERS: [&str; 2] = ["git-lfs", "git-crypt"];
const OF_A_FILTER: [&str; 6] = ["clean", "smudge", "filter-process", "--skip", "--", "%f"];
const OF_A_KEY: &str = "--key-name=";
const SIGNERS: [&str; 3] = ["gpg", "gpg2", "ssh-keygen"];
const SIGNERS_ELSEWHERE: [&str; 3] = [
    "/usr/local/MacGPG2/bin/gpg",
    "/usr/local/MacGPG2/bin/gpg2",
    "/Applications/1Password.app/Contents/MacOS/op-ssh-sign",
];
const KEEPERS: [&str; 7] = [
    "osxkeychain",
    "store",
    "cache",
    "manager",
    "manager-core",
    "libsecret",
    "oauth",
];
const OF_THE_FORGES: [&str; 2] = ["gh", "glab"];
const SSH: &str = "ssh";
const SSH_ALONE: [&str; 6] = ["-4", "-6", "-T", "-a", "-q", "-v"];
const SSH_SAYS: [&str; 5] = [
    "identitiesonly=yes",
    "identityagent=none",
    "addkeystoagent=yes",
    "usekeychain=yes",
    "forwardagent=no",
];
const NOWHERE: [&str; 2] = ["/dev/null", "none"];
const TAKES_THEIRS_OR_OURS: [&str; 2] = ["true", "/usr/bin/true"];
const RUNS_ITS_ADDRESS: &str = "ext::";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Setting {
    pub(super) section: String,
    pub(super) subsection: Option<String>,
    pub(super) key: String,
}

impl Setting {
    pub(super) fn is(&self, section: &str, key: &str) -> bool {
        self.section == section && self.subsection.is_none() && self.key == key
    }
}

impl fmt::Display for Setting {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.subsection {
            Some(subsection) => write!(out, "{}.{subsection}.{}", self.section, self.key),
            None => write!(out, "{}.{}", self.section, self.key),
        }
    }
}

pub(super) fn is_strange(setting: &Setting, value: &str, place: &Place) -> bool {
    let value = value.trim();
    let subsection = setting.subsection.as_deref();
    let of_lfs = |kind: &str| subsection.is_some_and(|name| name.starts_with(kind));
    let is_usual = match (setting.section.as_str(), setting.key.as_str()) {
        ("filter", "clean" | "smudge" | "process") => is_a_known_filter(value),
        ("core", "hookspath") => stays_inside(value, place),
        ("core", "sshcommand") => is_plain_ssh(value),
        ("core", "gitproxy" | "askpass" | "alternaterefscommand") => false,
        ("gc", "recentobjectshook") => false,
        ("hook", "command") => false,
        ("gpg", "program") => {
            is_installed(value, &SIGNERS) || SIGNERS_ELSEWHERE.contains(&unquoted(value).as_str())
        }
        ("gpg", "defaultkeycommand") => false,
        ("merge", "driver") => TAKES_THEIRS_OR_OURS.contains(&value),
        ("credential", "helper") => is_a_known_keeper(value),
        ("remote", "uploadpack") => value == "git-upload-pack",
        ("remote", "receivepack") => value == "git-receive-pack",
        ("remote", "vcs" | "proxy") => false,
        ("remote", "url" | "pushurl") => !value.starts_with(RUNS_ITS_ADDRESS),
        ("url", "insteadof" | "pushinsteadof") => {
            return subsection.is_some_and(|to| to.starts_with(RUNS_ITS_ADDRESS));
        }
        ("protocol", "allow") => {
            let opens_it = subsection.is_none_or(|name| name.eq_ignore_ascii_case("ext"));
            !opens_it || value.eq_ignore_ascii_case("never")
        }
        ("http", "sslverify") => return !is_yes(value),
        ("http", "savecookies") => !is_yes(value),
        ("http", "proxy" | "sslcainfo" | "sslcapath" | "proxysslcainfo" | "curloptresolve") => {
            false
        }
        ("lfs", "clean" | "smudge") => !of_lfs("extension."),
        ("lfs", "path") => !of_lfs("customtransfer."),
        _ => true,
    };
    !is_usual && !value.is_empty()
}

fn is_yes(value: &str) -> bool {
    let is_said = ["true", "yes", "on"]
        .iter()
        .any(|yes| value.eq_ignore_ascii_case(yes));
    is_said || value.parse::<i64>().is_ok_and(|number| number != 0)
}

fn unquoted(told: &str) -> String {
    told.replace(['"', '\''], "")
}

fn is_plain(told: &str) -> bool {
    let known = |letter: char| letter.is_alphanumeric() || " /._-=~%+@:,\"'".contains(letter);
    told.chars().all(known)
}

fn is_installed(program: &str, known: &[&str]) -> bool {
    let program = unquoted(program);
    match program.rsplit_once('/') {
        Some((folder, name)) => PLACES_OF_PROGRAMS.contains(&folder) && known.contains(&name),
        None => known.contains(&program.as_str()),
    }
}

fn is_a_known_filter(value: &str) -> bool {
    let told = unquoted(value);
    let mut words = told.split_whitespace();
    let is_known = |word: &str| OF_A_FILTER.contains(&word) || word.starts_with(OF_A_KEY);
    is_plain(value)
        && words
            .next()
            .is_some_and(|program| is_installed(program, &FILTERS))
        && words.all(is_known)
}

fn is_a_known_keeper(value: &str) -> bool {
    if !is_plain(value.trim_start_matches('!')) {
        return false;
    }
    let told = unquoted(value);
    let words: Vec<&str> = told.split_whitespace().collect();
    match words.as_slice() {
        [program, "auth", "git-credential"] => program
            .strip_prefix('!')
            .is_some_and(|program| is_installed(program, &OF_THE_FORGES)),
        ["cache", more @ ..] => more.iter().all(|word| {
            let word = word.strip_prefix("--timeout").unwrap_or(word);
            let time = word.strip_prefix('=').unwrap_or(word);
            time.chars().all(|letter| letter.is_ascii_digit())
        }),
        [keeper] => KEEPERS.contains(keeper),
        _ => false,
    }
}

fn is_plain_ssh(value: &str) -> bool {
    let told = unquoted(value);
    let mut words = told.split_whitespace();
    if !is_plain(value) || !words.next().is_some_and(|it| is_installed(it, &[SSH])) {
        return false;
    }
    while let Some(word) = words.next() {
        let is_known = match word {
            "-i" => words.next().is_some_and(|key| !key.starts_with('-')),
            "-p" => words.next().is_some_and(is_a_number),
            "-F" => words.next().is_some_and(|file| NOWHERE.contains(&file)),
            "-o" => words.next().is_some_and(says_something_known),
            _ => {
                SSH_ALONE.contains(&word)
                    || word.strip_prefix("-o").is_some_and(says_something_known)
            }
        };
        if !is_known {
            return false;
        }
    }
    true
}

fn is_a_number(word: &str) -> bool {
    word.parse::<u16>().is_ok()
}

fn says_something_known(option: &str) -> bool {
    let option = option.to_lowercase();
    SSH_SAYS.contains(&option.as_str()) || option.starts_with("identityfile=")
}

fn stays_inside(value: &str, place: &Place) -> bool {
    if value == NOWHERE[0] {
        return true;
    }
    let path = Path::new(value);
    match path.is_absolute() {
        true => place.holds(path),
        false => !value.starts_with('~') && never_climbs_out(path),
    }
}

fn never_climbs_out(path: &Path) -> bool {
    use std::path::Component;

    let mut depth = 0_i32;
    path.components().all(|part| {
        depth += match part {
            Component::Normal(_) => 1,
            Component::ParentDir => -1,
            _ => 0,
        };
        depth >= 0
    })
}
