use std::path::PathBuf;

use ade_core::PhoneLack;

const ABOUT: &str = "remote control";
const COMMAND: &str = "/remote-control";
const SIDES: [char; 3] = ['│', '┃', '\u{a0}'];
const BULLETS: [char; 8] = ['⎿', '●', '⏺', '•', '✗', '✘', '⚠', '·'];
const GONE: &str = "Remote Control disconnected";
const LONGEST: usize = 200;
const CONSENT: [&str; 2] = ["Enable Remote Control", "Never mind"];
const KEYS: [&str; 3] = ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "apiKeyHelper"];
const FLAGS: [&str; 5] = [
    "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC",
    "CLAUDE_CODE_DISABLE_FEATURE_FLAGS",
    "DISABLE_GROWTHBOOK",
    "DISABLE_TELEMETRY",
    "DO_NOT_TRACK",
];

#[derive(Clone, Copy)]
enum Told {
    Key,
    NoPlan,
    LongToken,
    Elsewhere,
    Setting,
    Organization,
    Flags,
    Trust,
    Offline,
    TakenOver,
    Ended,
}

const PHRASES: [(&str, Told); 18] = [
    ("requires claude.ai subscription auth", Told::Key),
    ("ANTHROPIC_API_KEY is set", Told::Key),
    ("requires a claude.ai subscription", Told::NoPlan),
    ("requires a full-scope login token", Told::LongToken),
    (
        "only available when using Claude via api.anthropic.com",
        Told::Elsewhere,
    ),
    ("disableRemoteControl", Told::Setting),
    ("disabled by your organization's policy", Told::Organization),
    (
        "turned off by your organization's policy",
        Told::Organization,
    ),
    ("requires feature-flag evaluation", Told::Flags),
    ("this device is not enrolled", Told::Trust),
    ("expired for trusted-device check", Told::Trust),
    ("Trusted devices now required", Told::Trust),
    ("Couldn't verify Remote Control eligibility", Told::Offline),
    ("Couldn't verify your organization's", Told::Offline),
    ("credentials fetch failed", Told::Offline),
    (
        "Couldn't reconnect to your Remote Control session",
        Told::Offline,
    ),
    ("Another connection took over", Told::TakenOver),
    ("was ended or archived", Told::Ended),
];

fn is_apart(letter: char) -> bool {
    letter.is_whitespace() || SIDES.contains(&letter)
}

fn squeezed(text: &str) -> String {
    let letters = text.chars().filter(|letter| !is_apart(*letter));
    let plain = letters.map(|letter| match letter {
        '’' => '\'',
        other => other,
    });
    plain.flat_map(char::to_lowercase).collect()
}

fn since_the_command(said: &str) -> &str {
    said.rfind(COMMAND).map_or(said, |at| {
        let after = &said[at + COMMAND.len()..];
        match squeezed(after).contains(&squeezed(ABOUT)) {
            true => after,
            false => said,
        }
    })
}

fn named(said: &str, names: &[&str]) -> Option<String> {
    let said = squeezed(said);
    let is_there = |name: &&&str| said.contains(&squeezed(name));
    names.iter().find(is_there).map(|name| (*name).to_owned())
}

pub fn refusal(said: &str, turned_off_in: impl FnOnce() -> Option<PathBuf>) -> Option<PhoneLack> {
    let said = since_the_command(said);
    let text = squeezed(said);
    let found = PHRASES
        .iter()
        .enumerate()
        .filter_map(|(order, (phrase, told))| {
            let at = text.rfind(&squeezed(phrase))?;
            Some((at, std::cmp::Reverse(order), *told))
        });
    let (at, _, told) = found.max_by_key(|(at, order, _)| (*at, *order))?;
    let is_a_setting = text[at..].contains(&squeezed("disableRemoteControl"));
    Some(match told {
        Told::Setting => turned_off_in().map_or(PhoneLack::ByOrganization, PhoneLack::ByFile),
        Told::Organization if is_a_setting => {
            turned_off_in().map_or(PhoneLack::ByOrganization, PhoneLack::ByFile)
        }
        Told::Organization => PhoneLack::ByOrganization,
        Told::Key => PhoneLack::Key(named(said, &KEYS)),
        Told::NoPlan => PhoneLack::NoPlan,
        Told::LongToken => PhoneLack::LongToken,
        Told::Elsewhere => PhoneLack::Elsewhere,
        Told::Flags => PhoneLack::Flags(named(said, &FLAGS)),
        Told::Trust => PhoneLack::Trust,
        Told::Offline => PhoneLack::Offline,
        Told::TakenOver => PhoneLack::TakenOver,
        Told::Ended => PhoneLack::Ended,
    })
}

pub fn has_left(said: &str) -> bool {
    let last = said.rfind(COMMAND).map(|at| &said[at..]);
    last.is_some_and(|said| squeezed(said).contains(&squeezed(GONE)))
}

pub fn asks_for_consent(said: &str) -> bool {
    let said = squeezed(said);
    CONSENT.iter().all(|word| said.contains(&squeezed(word)))
}

fn bare(line: &str) -> &str {
    line.trim_matches(|letter| is_apart(letter) || BULLETS.contains(&letter))
}

pub fn said_by_claude(said: &str) -> String {
    let lines: Vec<&str> = said.lines().map(bare).collect();
    let is_about = |line: &&str| {
        let line = line.to_lowercase();
        line.contains(ABOUT) && !line.starts_with(COMMAND)
    };
    let Some(at) = lines.iter().rposition(is_about) else {
        return String::new();
    };
    let whole: Vec<&str> = lines[at..]
        .iter()
        .take_while(|line| !line.is_empty())
        .copied()
        .collect();
    crate::describe::shorten(&whole.join(" "), LONGEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lack(said: &str) -> Option<PhoneLack> {
        refusal(said, || None)
    }

    #[test]
    fn a_line_cut_by_the_edge_of_the_terminal_is_read_whole() {
        let said =
            "│ Remote Control requires a full-scope │\n│ login token. Long-lived tokens …    │";
        assert_eq!(lack(said), Some(PhoneLack::LongToken));
    }

    #[test]
    fn the_last_word_counts_and_what_was_before_the_command_does_not() {
        let before = "Remote Control requires a claude.ai subscription.\n";
        let after =
            "/remote-control\n  ⎿  Remote Control disconnected: Another connection took over";
        assert_eq!(
            lack(&format!("{before}{after}")),
            Some(PhoneLack::TakenOver)
        );
        assert_eq!(lack(before), Some(PhoneLack::NoPlan));
    }

    #[test]
    fn a_phone_has_left_only_when_the_last_command_says_so() {
        let left = "❯ /remote-control\n  ⎿  Remote Control disconnected.\n";
        assert!(has_left(left));
        let back = format!("{left}❯ /remote-control\n  ⎿  /remote-control is active\n");
        assert!(!has_left(&back));
        let panel = format!("{left}❯ /remote-control\n  Disconnect this session\n");
        assert!(!has_left(&panel), "the panel is open, nothing is pressed");
        assert!(!has_left("❯ hello"));
    }

    #[test]
    fn a_setting_is_blamed_on_its_file_and_without_one_on_the_organization() {
        let said = "Remote Control is disabled by your organization's policy (managed setting \
            `disableRemoteControl`).";
        let file = PathBuf::from("/work/shop/.claude/settings.json");
        let own = file.clone();
        assert_eq!(refusal(said, || Some(own)), Some(PhoneLack::ByFile(file)));
        assert_eq!(lack(said), Some(PhoneLack::ByOrganization));
    }

    #[test]
    fn an_unknown_line_is_not_guessed_and_told_as_it_is() {
        let said = "❯ /remote-control\n  ⎿  Remote Control failed: the moon is in the way\n     of \
            this session\n\n❯ \n";
        assert_eq!(lack(said), None);
        assert_eq!(
            said_by_claude(said),
            "Remote Control failed: the moon is in the way of this session"
        );
        assert_eq!(said_by_claude("nothing about it"), "");
    }
}
