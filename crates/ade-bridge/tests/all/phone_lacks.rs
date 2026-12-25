use std::path::{Path, PathBuf};

use ade_bridge::phone::{asks_for_consent, refusal, said_by_claude};
use ade_core::PhoneLack;

const SAMPLES: &str = "tests/fixtures/phone";
const SETTINGS: &str = "/work/shop/.claude/settings.json";

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLES)
}

fn sample(name: &str) -> String {
    let file = folder().join(name).with_extension("txt");
    std::fs::read_to_string(&file).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn known() -> Vec<(&'static str, PhoneLack)> {
    let key = |name: &str| PhoneLack::Key(Some(name.to_owned()));
    let flag = |name: &str| PhoneLack::Flags(Some(name.to_owned()));
    vec![
        ("key", key("ANTHROPIC_API_KEY")),
        ("key_helper", key("apiKeyHelper")),
        ("no_plan", PhoneLack::NoPlan),
        ("long_token", PhoneLack::LongToken),
        ("elsewhere", PhoneLack::Elsewhere),
        ("by_organization", PhoneLack::ByOrganization),
        ("turned_off", PhoneLack::ByOrganization),
        ("by_file", PhoneLack::ByFile(PathBuf::from(SETTINGS))),
        ("flags", flag("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC")),
        ("flags_telemetry", flag("DISABLE_TELEMETRY")),
        ("trust", PhoneLack::Trust),
        ("trust_expired", PhoneLack::Trust),
        ("offline", PhoneLack::Offline),
        ("offline_policy", PhoneLack::Offline),
        ("offline_credentials", PhoneLack::Offline),
        ("offline_resume", PhoneLack::Offline),
        ("taken_over", PhoneLack::TakenOver),
        ("ended", PhoneLack::Ended),
    ]
}

#[test]
fn every_sample_of_a_refusal_has_its_own_reason() {
    for (name, lack) in known() {
        let read = refusal(&sample(name), || Some(PathBuf::from(SETTINGS)));
        assert_eq!(read, Some(lack), "{name}");
        assert!(!asks_for_consent(&sample(name)), "{name}");
    }
}

#[test]
fn a_refusal_without_a_sample_is_told_in_the_words_of_claude_code() {
    let said = sample("unknown");
    assert_eq!(refusal(&said, || None), None);
    assert_eq!(
        said_by_claude(&said),
        "Remote Control got an unexpected server response. Run `claude update`, then try again."
    );
}

#[test]
fn the_question_for_consent_is_known_and_is_no_refusal() {
    let said = sample("consent");
    assert!(asks_for_consent(&said));
    assert_eq!(refusal(&said, || None), None);
}

#[test]
fn no_sample_lies_unread() {
    let read = known().into_iter().map(|(name, _)| name.to_owned());
    let mut read: Vec<String> = read.collect();
    read.extend(["unknown", "consent"].map(str::to_owned));
    read.sort_unstable();
    let entries = std::fs::read_dir(folder()).unwrap();
    let names = entries.map(|entry| entry.unwrap().path());
    let mut found: Vec<String> = names
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    found.sort_unstable();
    assert_eq!(found, read);
}
