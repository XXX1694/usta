use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CliVersion([u32; 3]);

impl CliVersion {
    pub const TELLS_WHAT_IT_SAYS: Self = Self([2, 1, 152]);
    pub const SENDS_NOW: Self = Self([2, 1, 275]);
    pub const TELLS_THE_ACCOUNT_SAFELY: Self = Self([2, 1, 317]);
    pub const ANSWERS_FROM_THE_PHONE: Self = Self([2, 1, 339]);
    pub const TELLS_WHY_A_GOAL_ENDED: Self = Self([2, 1, 358]);

    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self([major, minor, patch])
    }

    pub fn parse(told: &str) -> Option<Self> {
        let mut parts = told
            .split_whitespace()
            .find(|word| word.starts_with(|first: char| first.is_ascii_digit()))?
            .split(|part: char| !part.is_ascii_digit())
            .map(|part| part.parse().ok());
        Some(Self([parts.next()??, parts.next()??, parts.next()??]))
    }
}

impl fmt::Display for CliVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.0;
        write!(formatter, "{major}.{minor}.{patch}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_read_around_the_words_beside_it() {
        let known = CliVersion::new(2, 1, 353);
        for told in [
            "2.1.353 (Claude Code)",
            "Claude Code 2.1.353",
            "2.1.353-rc1",
        ] {
            assert_eq!(CliVersion::parse(told), Some(known), "{told}");
        }
        assert_eq!(known.to_string(), "2.1.353");
    }

    #[test]
    fn what_is_not_a_version_is_not_guessed() {
        for unknown in ["", "claude: not found", "2.1", "two.one.three"] {
            assert_eq!(CliVersion::parse(unknown), None, "{unknown}");
        }
    }
}
