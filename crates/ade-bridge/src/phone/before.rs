use ade_core::PhoneLack;

use crate::readiness::{Account, ClaudeCode, CliVersion, Method, Readiness};

pub const LEAST: CliVersion = CliVersion::ANSWERS_FROM_THE_PHONE;

fn of_the_program(claude: &ClaudeCode) -> Option<PhoneLack> {
    match claude {
        ClaudeCode::Missing | ClaudeCode::Broken => Some(PhoneLack::Missing),
        ClaudeCode::Found(installed) | ClaudeCode::Outdated(installed) => installed
            .version
            .filter(|version| *version < LEAST)
            .map(|version| PhoneLack::Old(version.to_string())),
        ClaudeCode::Checking | ClaudeCode::Silent(_) => None,
    }
}

fn of_the_account(account: &Account) -> Option<PhoneLack> {
    match account {
        Account::SignedOut => Some(PhoneLack::SignedOut),
        Account::Expired => Some(PhoneLack::Expired),
        Account::SignedIn(Method::ApiKey) => Some(PhoneLack::Key(None)),
        Account::SignedIn(Method::LongLived) => Some(PhoneLack::LongToken),
        Account::SignedIn(Method::Cloud(_) | Method::Gateway) => Some(PhoneLack::Elsewhere),
        Account::SignedIn(Method::Subscription(_) | Method::Other)
        | Account::Checking
        | Account::Unknown(_) => None,
    }
}

pub fn known_before(readiness: &Readiness) -> Option<PhoneLack> {
    of_the_program(&readiness.claude).or_else(|| of_the_account(&readiness.account))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readiness::{Installed, Untold};

    fn found(version: CliVersion) -> ClaudeCode {
        ClaudeCode::Found(Installed {
            version: Some(version),
            aside: None,
        })
    }

    #[test]
    fn what_is_missing_is_known_before_anybody_asks() {
        let new = || found(CliVersion::new(2, 1, 358));
        let signed = Account::SignedIn;
        let plan = || signed(Method::Subscription(None));
        for (claude, account, lack) in [
            (
                ClaudeCode::Missing,
                Account::Checking,
                Some(PhoneLack::Missing),
            ),
            (
                found(CliVersion::new(2, 1, 310)),
                plan(),
                Some(PhoneLack::Old("2.1.310".to_owned())),
            ),
            (found(LEAST), plan(), None),
            (new(), Account::SignedOut, Some(PhoneLack::SignedOut)),
            (new(), Account::Expired, Some(PhoneLack::Expired)),
            (new(), signed(Method::ApiKey), Some(PhoneLack::Key(None))),
            (new(), signed(Method::LongLived), Some(PhoneLack::LongToken)),
            (new(), signed(Method::Gateway), Some(PhoneLack::Elsewhere)),
            (
                new(),
                signed(Method::Cloud("bedrock".to_owned())),
                Some(PhoneLack::Elsewhere),
            ),
            (new(), Account::Unknown(Untold::NoAnswer), None),
            (ClaudeCode::Checking, Account::Checking, None),
        ] {
            let known = Readiness { claude, account };
            assert_eq!(known_before(&known), lack, "{known:?}");
        }
    }
}
