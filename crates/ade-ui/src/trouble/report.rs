use std::path::Path;
use std::process::{Command, Stdio};

use ade_core::{Cause, Trouble};

const SYSTEM: &str = "/System/Library/CoreServices/SystemVersion.plist";
const SYSCTL: &str = "/usr/sbin/sysctl";
const CHIP: &str = "machdep.cpu.brand_string";
const PATH: &str = "<path>";
const EMAIL: &str = "<email>";
const KEY: &str = "<key>";
const NAME: &str = "<name>";
const DENIED: &str = " denied to ";
const LEFT_OUT: &str = "The last lines of the terminal are left out, they may hold your work.";
const KEYS: [&str; 14] = [
    "sk-",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "npm_",
    "AIza",
    "AKIA",
    "ASIA",
];
const PAGES_OF_CLAUDE: [&str; 3] = ["claude.ai", "claude.com", "anthropic.com"];
const KNOWN_HOSTS: [&str; 5] = [
    "github.com",
    "gitlab.com",
    "bitbucket.org",
    "localhost",
    "127.0.0.1",
];
const HOST: &str = "<host>";
const BEARER: &str = "bearer";
const SCHEME: &str = "://";
const HARMLESS: [&str; 3] = ["req_", "claude-", "msg_"];
const LOOKS_LIKE_A_KEY: usize = 20;
const QUOTES: [char; 3] = ['"', '\'', '`'];
const WRAPPING: [char; 9] = ['(', ')', '[', ']', '{', '}', ',', ';', '<'];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Versions {
    pub usta: String,
    pub build: Option<String>,
    pub macos: Option<String>,
    pub chip: Option<String>,
    pub claude: Option<String>,
}

fn chip() -> Option<String> {
    let told = Command::new(SYSCTL)
        .args(["-n", CHIP])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let name = String::from_utf8_lossy(&told.stdout).trim().to_owned();
    Some(name).filter(|name| !name.is_empty())
}

impl Versions {
    pub fn read(claude: Option<String>) -> Self {
        let value = |file: &Path, key: &str| {
            let text = std::fs::read_to_string(file).ok()?;
            plist_value(&text, key)
        };
        let info = std::env::current_exe()
            .ok()
            .and_then(|exe| Some(exe.parent()?.parent()?.join("Info.plist")));
        Self {
            usta: env!("CARGO_PKG_VERSION").to_owned(),
            build: info.and_then(|info| value(&info, "CFBundleVersion")),
            macos: value(Path::new(SYSTEM), "ProductVersion"),
            chip: chip(),
            claude,
        }
    }

    pub(crate) fn usta(&self) -> String {
        let build = self.build.as_ref();
        let build = build.filter(|build| **build != self.usta);
        let build = build.map(|build| format!(" ({build})"));
        format!("{}{}", self.usta, build.unwrap_or_default())
    }

    pub(crate) fn line(&self) -> String {
        let chip = self.chip.as_ref().map(|chip| format!(" on {chip}"));
        let known = |name: &str, version: &Option<String>| {
            let version = version.as_deref().unwrap_or("unknown");
            format!("{name} {version}")
        };
        format!(
            "Usta {}, {}{}, {}",
            self.usta(),
            known("macOS", &self.macos),
            chip.unwrap_or_default(),
            known("Claude Code", &self.claude)
        )
    }
}

fn plist_value(text: &str, key: &str) -> Option<String> {
    let (_, after) = text.split_once(&format!("<key>{key}</key>"))?;
    let (_, after) = after.split_once("<string>")?;
    let (value, _) = after.split_once("</string>")?;
    Some(value.trim().to_owned()).filter(|value| !value.is_empty())
}

pub fn report(trouble: &Trouble, versions: &Versions) -> String {
    let mut lines = vec![
        versions.line(),
        format!("Trouble: {}", trouble.cause.brief()),
    ];
    lines.extend(trouble.code.as_ref().map(|code| format!("Code: {code}")));
    lines.push(format!(
        "Seen: {} UTC",
        trouble.since.format("%Y-%m-%d %H:%M")
    ));
    match &trouble.said {
        Some(_) if shows_the_work(&trouble.cause) => lines.push(LEFT_OUT.to_owned()),
        Some(said) => {
            lines.push("Claude Code said:".to_owned());
            lines.extend(said.lines().map(|line| format!("> {}", scrubbed(line))));
        }
        None => {}
    }
    lines.join("\n")
}

fn shows_the_work(cause: &Cause) -> bool {
    matches!(cause, Cause::Crashed { .. } | Cause::Killed { .. })
}

pub fn scrubbed(line: &str) -> String {
    let Some((before, after)) = line.split_once(DENIED) else {
        return without_places(line);
    };
    let rest = after.split_once(char::is_whitespace);
    let rest = rest.map_or(String::new(), |(_, rest)| {
        format!(" {}", without_places(rest))
    });
    format!("{}{DENIED}{NAME}{rest}", without_places(before))
}

fn without_places(line: &str) -> String {
    let mut clean = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(QUOTES) {
        let quote = &rest[at..=at];
        let inside = &rest[at + 1..];
        let end = inside.find(quote).filter(|_| starts_a_path(inside));
        clean.push_str(&words_hidden(&rest[..at]));
        clean.push_str(quote);
        rest = inside;
        if let Some(end) = end {
            clean.push_str(PATH);
            clean.push_str(quote);
            rest = &inside[end + 1..];
        }
    }
    clean.push_str(&words_hidden(rest));
    clean
}

fn starts_a_path(text: &str) -> bool {
    text.starts_with('/') || text.starts_with("~/")
}

fn words_hidden(text: &str) -> String {
    let mut follows_bearer = false;
    text.split_inclusive(|letter: char| letter.is_whitespace() || WRAPPING.contains(&letter))
        .map(|piece| {
            let word = piece.trim_end_matches(|letter: char| {
                letter.is_whitespace() || WRAPPING.contains(&letter)
            });
            let shown = match follows_bearer && !word.is_empty() {
                true => KEY.to_owned(),
                false => hidden(word),
            };
            if !word.is_empty() {
                follows_bearer = word.eq_ignore_ascii_case(BEARER);
            }
            format!("{shown}{}", &piece[word.len()..])
        })
        .collect()
}

fn looks_like_a_key(word: &str) -> bool {
    let value = word.rsplit(['=', ':']).next().unwrap_or(word);
    value.len() >= LOOKS_LIKE_A_KEY
        && value.chars().any(|letter| letter.is_ascii_digit())
        && value.chars().any(|letter| letter.is_ascii_alphabetic())
        && !HARMLESS.iter().any(|known| value.starts_with(known))
        && !value.contains('/')
}

fn is_a_person(word: &str) -> bool {
    word.split_once('@')
        .is_some_and(|(name, place)| !name.is_empty() && !place.is_empty())
}

fn hidden(word: &str) -> String {
    if let Some((scheme, place)) = word.split_once(SCHEME) {
        return page_hidden(scheme, place);
    }
    let shown = if KEYS.iter().any(|key| word.contains(key)) || looks_like_a_key(word) {
        KEY
    } else if is_a_person(word) {
        EMAIL
    } else if leads_somewhere(word) {
        PATH
    } else {
        word
    };
    shown.to_owned()
}

fn page_hidden(scheme: &str, place: &str) -> String {
    let place = place.split(['?', '#']).next().unwrap_or(place);
    let (host, path) = place.split_once('/').unwrap_or((place, ""));
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let name = host.split_once(':').map_or(host, |(name, _)| name);
    let is_of = |known: &str| {
        let below = name.strip_suffix(known);
        below.is_some_and(|below| below.is_empty() || below.ends_with('.'))
    };
    let has_a_key = KEYS.iter().any(|key| path.contains(key));
    if PAGES_OF_CLAUDE.iter().any(|known| is_of(known)) && !has_a_key {
        return match path.is_empty() {
            true => format!("{scheme}{SCHEME}{host}"),
            false => format!("{scheme}{SCHEME}{host}/{path}"),
        };
    }
    let host = match KNOWN_HOSTS.iter().any(|known| is_of(known)) {
        true => host,
        false => HOST,
    };
    match path.is_empty() {
        true => format!("{scheme}{SCHEME}{host}"),
        false => format!("{scheme}{SCHEME}{host}/{PATH}"),
    }
}

pub(crate) fn without_credentials(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(SCHEME) {
        clean.push_str(before);
        clean.push_str(SCHEME);
        let ends = after.find(|letter: char| {
            letter.is_whitespace() || letter == '/' || QUOTES.contains(&letter)
        });
        let host = &after[..ends.unwrap_or(after.len())];
        let skipped = host.rfind('@').map_or(0, |at| at + 1);
        rest = &after[skipped..];
    }
    clean.push_str(rest);
    clean
}

fn leads_somewhere(word: &str) -> bool {
    let inner = word.char_indices().skip(1).any(|(_, letter)| letter == '/');
    let is_share = word
        .split('/')
        .all(|part| part.chars().all(|letter| letter.is_ascii_digit()));
    inner && !is_share
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;

    use super::*;

    #[test]
    fn what_is_copied_names_no_person_no_path_and_no_key() {
        let mut trouble = Trouble::new(Cause::Unknown).with_code("1").with_words(
            "Error: cannot open '/Users/dev/work/secret shop/.env' for dev@example.com\n\
             key sk-ant-api03-abc, see https://claude.ai/x?token=1, request req_01",
        );
        trouble.since = DateTime::from_timestamp(1_798_000_000, 0).unwrap();
        let versions = Versions {
            usta: "0.2.0".to_owned(),
            build: Some("31".to_owned()),
            macos: Some("15.6".to_owned()),
            chip: Some("Apple M3 Pro".to_owned()),
            claude: None,
        };
        let told = report(&trouble, &versions);
        assert_eq!(
            told,
            "Usta 0.2.0 (31), macOS 15.6 on Apple M3 Pro, Claude Code unknown\n\
             Trouble: Stopped, reason unknown\n\
             Code: 1\n\
             Seen: 2026-12-23 04:26 UTC\n\
             Claude Code said:\n\
             > Error: cannot open '<path>' for <email>\n\
             > key <key>, see https://claude.ai/x, request req_01"
        );
    }

    #[test]
    fn the_last_screen_of_a_working_agent_is_not_copied() {
        for cause in [
            Cause::Crashed { code: 1 },
            Cause::Killed { signal: Some(9) },
        ] {
            let trouble = Trouble::new(cause).with_words("let secret_total = 42;");
            let told = report(&trouble, &Versions::default());
            assert!(!told.contains("secret_total"), "{told}");
            assert!(told.ends_with(LEFT_OUT), "{told}");
        }
    }

    #[test]
    fn a_value_is_found_by_its_key() {
        let text =
            "<key>A</key><string>1</string>\n<key>ProductVersion</key>\n\t<string>15.6</string>";
        assert_eq!(plist_value(text, "ProductVersion").as_deref(), Some("15.6"));
        assert_eq!(plist_value(text, "B"), None);
    }

    #[test]
    fn ordinary_words_stay() {
        let said = "API Error: 529 Overloaded · /compact or /clear, 3/4 done";
        assert_eq!(scrubbed(said), said);
        let quoted = "it's the shell's fault";
        assert_eq!(scrubbed(quoted), quoted);
    }

    #[test]
    fn a_name_and_a_key_are_hidden_whatever_they_look_like() {
        for (said, clean) in [
            ("signed in as anna@macbook", "signed in as <email>"),
            (
                "ERROR: Permission to co/shop.git denied to anna-b.",
                "ERROR: Permission to <path> denied to <name>",
            ),
            (
                "Authorization: Bearer abc123",
                "Authorization: Bearer <key>",
            ),
            ("token xoxb-1234567890-abcdefghij.", "token <key>"),
            ("TOKEN=a1b2c3d4e5f6a7b8c9d0e1f2 failed", "<key> failed"),
        ] {
            assert_eq!(scrubbed(said), clean);
        }
        for said in [
            "request req_011CVabcdefghijkl1234567",
            "model claude-opus-5-6-20260101 not found",
            "see @types and code.claude.com",
            "ERR_TLS_CERT_ALTNAME_INVALID",
        ] {
            assert_eq!(scrubbed(said), said);
        }
    }

    #[test]
    fn an_address_keeps_only_what_everybody_knows() {
        for (said, clean) in [
            (
                "https://github.com/owner/repo.git",
                "https://github.com/<path>",
            ),
            (
                "https://token@github.com/owner/repo",
                "https://github.com/<path>",
            ),
            ("https://git.corp.internal:8443/a", "https://<host>/<path>"),
            ("ssh://git@github.com/owner/repo", "ssh://github.com/<path>"),
            ("https://notgithub.com/a", "https://<host>/<path>"),
            ("http://localhost:5173", "http://localhost:5173"),
            (
                "see https://support.claude.com/en/articles/1?x=2",
                "see https://support.claude.com/en/articles/1",
            ),
        ] {
            assert_eq!(scrubbed(said), clean);
        }
    }

    #[test]
    fn a_path_is_hidden_with_and_without_quotes() {
        for (said, clean) in [
            ("in ~/work/shop now", "in <path> now"),
            ("open \"/Users/я/мой проект\"!", "open \"<path>\"!"),
            ("(src/main.rs:3)", "(<path>)"),
        ] {
            assert_eq!(scrubbed(said), clean);
        }
    }
}
