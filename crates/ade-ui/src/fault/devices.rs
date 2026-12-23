use std::path::PathBuf;

use ade_devices::Lack;
use gpui_kit::assets::IconName;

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
            "Xcode is not on this Mac",
            "The iPhone simulator comes with it. It is free in the App Store, and large.",
        )
        .mended_by(page(XCODE)),
        Lack::XcodeNotChosen => Fault::new(
            "xcode-not-chosen",
            IconName::Smartphone,
            "Xcode is here, but this Mac uses other tools",
            "Point it at Xcode once, it asks for the password of this Mac.",
        )
        .mended_by(Mend::Run(Errand::ChooseXcode)),
        Lack::XcodeLicence => Fault::new(
            "xcode-licence",
            IconName::FileText,
            "Xcode waits for a consent",
            "Read its licence and agree once, it asks for the password of this Mac.",
        )
        .mended_by(Mend::Run(Errand::AcceptLicence)),
        Lack::Simulator => Fault::new(
            "simulator-missing",
            IconName::Smartphone,
            "There is no iPhone simulator yet",
            "Xcode downloads one for the current iOS. It is large and takes a while.",
        )
        .mended_by(Mend::Run(Errand::DownloadSimulator)),
        Lack::SimulatorSilent => Fault::new(
            "simulator-silent",
            IconName::Smartphone,
            "The iPhone simulator does not answer",
            "Open Xcode once, it may want to finish its setup. Usta looks again by itself.",
        )
        .mended_by(Mend::OpenApp(XCODE_APP.into(), "Open Xcode")),
        Lack::Axe => Fault::new(
            "axe-missing",
            IconName::ScanText,
            "Agents cannot see the simulator yet",
            "They read and tap its screen with AXe, a small free tool.",
        )
        .mended_by(match around.has_homebrew {
            true => Mend::Run(Errand::InstallAxe),
            false => page(AXE),
        }),
        Lack::AndroidTools => Fault::new(
            "android-tools-missing",
            IconName::Smartphone,
            "The Android tools are not on this Mac",
            "Android Studio brings them and an emulator. It is free. Open it once after.",
        )
        .mended_by(page(STUDIO)),
        Lack::AndroidDevice => Fault::new(
            "android-device-missing",
            IconName::Smartphone,
            "There is no Android device yet",
            "Make a virtual one in Android Studio: More Actions, Virtual Device Manager.",
        )
        .mended_by(match &around.android_studio {
            Some(studio) => Mend::OpenApp(studio.clone(), "Open Android Studio"),
            None => page(STUDIO),
        }),
        Lack::Chrome => Fault::new(
            "chrome-missing",
            IconName::Globe,
            "Agents cannot look at the page yet",
            "They do it in Chrome, and it is not on this Mac. It is free.",
        )
        .mended_by(page(CHROME)),
    }
    .quiet()
}

pub(crate) fn page_label(address: &str) -> Option<&'static str> {
    match address {
        XCODE => Some("Get Xcode"),
        STUDIO => Some("Get Android Studio"),
        CHROME => Some("Get Chrome"),
        AXE => Some("Get AXe"),
        super::server::NODE => Some("Get Node.js"),
        super::storage::NEWEST => Some("Get the newest Usta"),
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
