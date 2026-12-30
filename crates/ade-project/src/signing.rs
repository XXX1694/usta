#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Signing {
    NoTeam,
    NoProfile,
    Expired,
    NotThisPhone,
    Untrusted,
    Locked,
    DeveloperMode,
}

const SIGNS: [(Signing, &[&str]); 7] = [
    (
        Signing::Expired,
        &["profile has expired", "profile is expired", "0xe8008011"],
    ),
    (
        Signing::NotThisPhone,
        &[
            "doesn't include the currently selected device",
            "doesn't include device",
            "cannot be installed on this device",
            "0xe8008012",
        ],
    ),
    (
        Signing::NoTeam,
        &[
            "requires a development team",
            "requires a selected development team",
            "no valid code signing certificates were found",
            "no development certificates available",
            "no account for team",
            "no accounts: add a new account",
        ],
    ),
    (
        Signing::NoProfile,
        &[
            "no profiles for",
            "requires a provisioning profile",
            "valid provisioning profile for this executable was not found",
            "0xe8008015",
        ],
    ),
    (
        Signing::Untrusted,
        &["explicitly trusted by the user", "untrusted developer"],
    ),
    (
        Signing::Locked,
        &[
            "was not, or could not be, unlocked",
            "device is locked",
            "is locked. to use",
        ],
    ),
    (
        Signing::DeveloperMode,
        &[
            "developer mode disabled",
            "developer mode is disabled",
            "enable developer mode",
            "requires developer mode",
        ],
    ),
];

pub fn why_not_signed(printed: &str) -> Option<Signing> {
    let said = printed.replace('\u{2019}', "'").to_lowercase();
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    SIGNS
        .iter()
        .find(|(_, signs)| signs.iter().any(|sign| said.contains(sign)))
        .map(|(why, _)| *why)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_xcode_flutter_and_devicectl_say_leads_to_one_reason() {
        for (printed, why) in [
            (
                "/work/Shop.xcodeproj: error: Signing for \"Shop\" requires a development team. \
                 Select a development team in the Signing & Capabilities editor. (in target 'Shop')",
                Signing::NoTeam,
            ),
            (
                "No valid code signing certificates were found\nYou can connect to your Apple \
                 Developer account by signing in with your Apple ID",
                Signing::NoTeam,
            ),
            (
                "error: No profiles for 'com.example.shop' were found: Xcode couldn't find any iOS \
                 App Development provisioning profiles matching 'com.example.shop'.",
                Signing::NoProfile,
            ),
            (
                "Failed to install the app on the device. The provisioning\nprofile has expired.",
                Signing::Expired,
            ),
            (
                "error: Provisioning profile \"iOS Team Provisioning Profile: *\" doesn\u{2019}t \
                 include the currently selected device \"Test phone\" (identifier 00008120).",
                Signing::NotThisPhone,
            ),
            (
                "Unable to launch com.example.shop because it has an invalid code signature, \
                 inadequate entitlements or its profile has not been explicitly trusted by the \
                 user.",
                Signing::Untrusted,
            ),
            (
                "Unable to launch com.example.shop because the device was not, or could not be, \
                 unlocked.",
                Signing::Locked,
            ),
            (
                "error: Developer Mode disabled: To use Test phone for development, enable \
                 Developer Mode in Settings \u{2192} Privacy & Security.",
                Signing::DeveloperMode,
            ),
        ] {
            assert_eq!(why_not_signed(printed), Some(why), "{printed}");
        }
        assert_eq!(why_not_signed("** BUILD FAILED **"), None);
        assert_eq!(why_not_signed("Error: Port 5173 is already in use"), None);
    }
}
