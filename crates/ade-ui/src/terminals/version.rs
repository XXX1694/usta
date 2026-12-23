use ade_bridge::readiness::CliVersion;

const ALIASES_ARE_LATEST: CliVersion = CliVersion::new(2, 1, 354);

const LATEST: [(&str, &str); 2] = [
    ("ANTHROPIC_DEFAULT_OPUS_MODEL", "claude-opus-5-6"),
    ("ANTHROPIC_DEFAULT_SONNET_MODEL", "claude-sonnet-5-6"),
];

pub fn pinned_models(version: Option<CliVersion>) -> &'static [(&'static str, &'static str)] {
    if version.is_none_or(|version| version < ALIASES_ARE_LATEST) {
        &LATEST
    } else {
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinned(told: &str) -> Vec<&'static str> {
        pinned_models(CliVersion::parse(told))
            .iter()
            .map(|(_, model)| *model)
            .collect()
    }

    #[test]
    fn a_cli_whose_aliases_are_behind_is_given_the_latest_models() {
        let latest = ["claude-opus-5-6", "claude-sonnet-5-6"];
        for old in ["2.1.353 (Claude Code)", "2.1.99", "2.0.400", "1.9.999"] {
            assert_eq!(pinned(old), latest, "{old}");
        }
        assert_eq!(
            pinned_models(CliVersion::parse("2.1.353"))
                .iter()
                .map(|(name, _)| *name)
                .collect::<Vec<_>>(),
            [
                "ANTHROPIC_DEFAULT_OPUS_MODEL",
                "ANTHROPIC_DEFAULT_SONNET_MODEL"
            ]
        );
    }

    #[test]
    fn a_newer_cli_follows_its_own_aliases() {
        for new in ["2.1.354 (Claude Code)", "2.1.1000", "2.2.0", "3.0.0-beta.1"] {
            assert!(pinned(new).is_empty(), "{new}");
        }
    }

    #[test]
    fn a_cli_that_did_not_tell_its_version_is_given_the_latest_models() {
        for unknown in ["", "claude: not found", "2.1", "two.one.three"] {
            assert_eq!(CliVersion::parse(unknown), None, "{unknown}");
            assert_eq!(pinned(unknown), ["claude-opus-5-6", "claude-sonnet-5-6"]);
        }
    }
}
