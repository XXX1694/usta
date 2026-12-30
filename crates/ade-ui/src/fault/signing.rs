use ade_core::SessionId;
use ade_project::Signing;
use ade_words as say;
use gpui_kit::assets::IconName;

use super::mend::Program;
use super::{Fault, Mend};

const XCODE_APP: &str = "/Applications/Xcode.app";

pub(super) fn about_signing(session: SessionId, why: Signing) -> Fault {
    let again = Mend::RunApp(session);
    let in_xcode = Mend::OpenApp(XCODE_APP.into(), Program::Xcode);
    let of_xcode = |fault: Fault| fault.mended_by(in_xcode).or_by(Mend::RunApp(session));
    let (key, phone) = (IconName::KeyRound, IconName::Smartphone);
    match why {
        Signing::NoTeam => of_xcode(Fault::new(
            "signing-no-team",
            key,
            say::fault::no_team_to_sign,
            say::fault::choose_the_team,
        )),
        Signing::NoProfile => of_xcode(Fault::new(
            "signing-no-profile",
            key,
            say::fault::no_profile_for_app,
            say::fault::let_xcode_manage_signing,
        )),
        Signing::Expired => of_xcode(Fault::new(
            "signing-expired",
            key,
            say::fault::profile_ran_out,
            say::fault::free_profile_lives_a_week,
        )),
        Signing::NotThisPhone => of_xcode(Fault::new(
            "signing-other-phone",
            key,
            say::fault::phone_not_in_profile,
            say::fault::xcode_adds_the_phone,
        )),
        Signing::Untrusted => Fault::new(
            "signing-untrusted",
            phone,
            say::fault::developer_not_trusted,
            say::fault::trust_the_developer,
        )
        .mended_by(again),
        Signing::Locked => Fault::new(
            "iphone-locked",
            IconName::Lock,
            say::fault::iphone_is_locked,
            say::fault::unlock_and_run_again,
        )
        .mended_by(again),
        Signing::DeveloperMode => Fault::new(
            "developer-mode-off",
            phone,
            say::fault::developer_mode_is_off,
            say::fault::turn_developer_mode_on,
        )
        .mended_by(again),
    }
}

#[cfg(test)]
mod tests {
    use super::super::rules;
    use super::*;

    #[test]
    fn every_trouble_of_signing_says_what_to_do_next() {
        let faults = [
            Signing::NoTeam,
            Signing::NoProfile,
            Signing::Expired,
            Signing::NotThisPhone,
            Signing::Untrusted,
            Signing::Locked,
            Signing::DeveloperMode,
        ]
        .map(|why| about_signing(SessionId::new(), why));
        rules::hold_for(&faults);
        assert_eq!(faults[0].answer(), Some("Open Xcode"));
        assert_eq!(faults[4].answer(), Some("Run"));
    }
}
