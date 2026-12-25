use ade_words as say;
use std::path::PathBuf;

use ade_devices::Lack;
use gpui_kit::assets::IconName;

use super::mend::Program;
use super::{Errand, Fault, Mend};

const XCODE: &str = "https://apps.apple.com/app/xcode/id497799835";
const XCODE_APP: &str = "/Applications/Xcode.app";
const STUDIO: &str = "https://developer.android.com/studio";
const CHROME: &str = "https://www.google.com/chrome/";
const AXE: &str = "https://github.com/cameroncooke/AXe";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Around {
    pub has_homebrew: bool,
    pub android_studio: Option<PathBuf>,
}

pub(crate) fn about_lack(lack: Lack, around: &Around) -> Fault {
    let page = |address: &str| Mend::OpenPage(address.to_owned());
    match lack {
        Lack::Xcode => Fault::new(
            "xcode-missing",
            IconName::Smartphone,
            say::fault::xcode_is_not_on,
            say::fault::iphone_simulator_comes_with,
        )
        .mended_by(page(XCODE)),
        Lack::XcodeNotChosen => Fault::new(
            "xcode-not-chosen",
            IconName::Smartphone,
            say::fault::xcode_is_here_but,
            say::fault::point_it_at_xcode,
        )
        .mended_by(Mend::Run(Errand::ChooseXcode)),
        Lack::XcodeLicence => Fault::new(
            "xcode-licence",
            IconName::FileText,
            say::fault::xcode_waits_for_consent,
            say::fault::read_its_licence_and,
        )
        .mended_by(Mend::Run(Errand::AcceptLicence)),
        Lack::Simulator => Fault::new(
            "simulator-missing",
            IconName::Smartphone,
            say::fault::there_is_no_iphone,
            say::fault::xcode_downloads_one_for,
        )
        .mended_by(Mend::Run(Errand::DownloadSimulator)),
        Lack::SimulatorSilent => Fault::new(
            "simulator-silent",
            IconName::Smartphone,
            say::fault::iphone_simulator_does_not,
            say::fault::open_xcode_once_it,
        )
        .mended_by(Mend::OpenApp(XCODE_APP.into(), Program::Xcode)),
        Lack::Axe => Fault::new(
            "axe-missing",
            IconName::ScanText,
            say::fault::agents_cannot_see_simulator,
            say::fault::they_read_and_tap,
        )
        .mended_by(match around.has_homebrew {
            true => Mend::Run(Errand::InstallAxe),
            false => page(AXE),
        }),
        Lack::AndroidTools => Fault::new(
            "android-tools-missing",
            IconName::Smartphone,
            say::fault::android_tools_are_not,
            say::fault::android_studio_brings_them,
        )
        .mended_by(page(STUDIO)),
        Lack::AndroidDevice => Fault::new(
            "android-device-missing",
            IconName::Smartphone,
            say::fault::there_is_no_android,
            say::fault::make_virtual_one_in,
        )
        .mended_by(match &around.android_studio {
            Some(studio) => Mend::OpenApp(studio.clone(), Program::AndroidStudio),
            None => page(STUDIO),
        }),
        Lack::Chrome => Fault::new(
            "chrome-missing",
            IconName::Globe,
            say::fault::agents_cannot_look_at,
            say::fault::they_do_it_in,
        )
        .mended_by(page(CHROME)),
    }
    .quiet()
}

pub(crate) fn page_label(address: &str) -> Option<&'static str> {
    match address {
        XCODE => Some(say::fault::get_xcode()),
        STUDIO => Some(say::fault::get_android_studio()),
        CHROME => Some(say::fault::get_chrome()),
        AXE => Some(say::fault::get_axe()),
        super::server::NODE => Some(say::fault::get_node_js()),
        super::storage::NEWEST => Some(say::fault::get_newest_usta()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::rules;
    use super::*;

    const EVERY: [Lack; 9] = [
        Lack::Xcode,
        Lack::XcodeNotChosen,
        Lack::XcodeLicence,
        Lack::Simulator,
        Lack::SimulatorSilent,
        Lack::Axe,
        Lack::AndroidTools,
        Lack::AndroidDevice,
        Lack::Chrome,
    ];

    #[test]
    fn every_missing_thing_has_its_own_words_and_one_button() {
        let around = Around::default();
        let faults: Vec<Fault> = EVERY
            .into_iter()
            .map(|lack| about_lack(lack, &around))
            .collect();
        rules::hold_for(&faults);
        for fault in &faults {
            assert!(
                fault.answer().is_some_and(|label| label != "Open its page"),
                "{fault:?}"
            );
            assert!(fault.also.is_none());
        }
    }

    #[test]
    fn what_is_on_this_mac_already_is_used() {
        let around = Around {
            has_homebrew: true,
            android_studio: Some("/Applications/Android Studio.app".into()),
        };
        let answer = |lack| about_lack(lack, &around).answer();
        assert_eq!(answer(Lack::Axe), Some("Install AXe…"));
        assert_eq!(answer(Lack::AndroidDevice), Some("Open Android Studio"));
        assert_eq!(
            about_lack(Lack::Axe, &Around::default()).answer(),
            Some("Get AXe")
        );
    }
}
