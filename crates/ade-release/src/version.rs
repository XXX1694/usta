type Number = (u32, u32, u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Beta(u64),
    Final,
    Unknown,
}

impl Step {
    fn of(build: Option<&str>) -> Option<Self> {
        build?.parse().ok().map(Self::Beta)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    number: Number,
    step: Step,
}

impl Release {
    pub fn installed(version: &str, build: Option<&str>) -> Option<Self> {
        Some(Self {
            number: number(version)?,
            step: Step::of(build).unwrap_or(Step::Final),
        })
    }

    pub fn tagged(tag: &str) -> Option<Self> {
        let bare = tag.strip_prefix('v').unwrap_or(tag);
        let (version, step) = match bare.split_once('-') {
            Some((version, rest)) => {
                let step = Step::of(rest.rsplit('.').next());
                (version, step.unwrap_or(Step::Unknown))
            }
            None => (bare, Step::Final),
        };
        Some(Self {
            number: number(version)?,
            step,
        })
    }

    pub fn is_newer_than(&self, here: &Self) -> bool {
        if self.number != here.number {
            return self.number > here.number;
        }
        match (self.step, here.step) {
            (Step::Beta(theirs), Step::Beta(ours)) => theirs > ours,
            (Step::Final, Step::Beta(_)) => true,
            _ => false,
        }
    }

    pub fn name_over(&self, here: &Self) -> String {
        match self.number == here.number {
            true => self.name(),
            false => self.short(),
        }
    }

    pub fn short(&self) -> String {
        let (major, minor, patch) = self.number;
        match patch {
            0 => format!("{major}.{minor}"),
            _ => format!("{major}.{minor}.{patch}"),
        }
    }

    pub fn is_after(&self, other: &Self) -> bool {
        self.number > other.number
    }

    pub fn tag(&self) -> String {
        let (major, minor, patch) = self.number;
        match self.step {
            Step::Beta(build) => format!("{major}.{minor}.{patch}-beta.{build}"),
            Step::Final | Step::Unknown => format!("{major}.{minor}.{patch}"),
        }
    }

    pub fn place_in_the_row(&self) -> usize {
        let (major, minor, patch) = self.number;
        let build = match self.step {
            Step::Beta(build) => build,
            Step::Final | Step::Unknown => 0,
        };
        let numbers = [
            u64::from(major) * 4,
            u64::from(minor) * 3,
            u64::from(patch),
            build,
        ];
        let place = numbers.into_iter().fold(0, u64::wrapping_add);
        usize::try_from(place).unwrap_or_default()
    }

    pub fn name(&self) -> String {
        let (major, minor, patch) = self.number;
        match self.step {
            Step::Beta(build) => format!("{major}.{minor}.{patch} ({build})"),
            Step::Final | Step::Unknown => format!("{major}.{minor}.{patch}"),
        }
    }
}

fn number(version: &str) -> Option<Number> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let number = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(number)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use ade_words::Tongue;

    use super::*;
    use crate::bundle::plist_value;

    fn is_newer(tag: &str, version: &str, build: Option<&str>) -> bool {
        let here = Release::installed(version, build).unwrap();
        Release::tagged(tag).is_some_and(|there| there.is_newer_than(&here))
    }

    #[test]
    fn a_release_is_newer_by_its_number_and_then_by_its_build() {
        for (tag, version, build, newer) in [
            ("v0.2.0-beta.41", "0.2.0", Some("31"), true),
            ("v0.2.0-beta.31", "0.2.0", Some("31"), false),
            ("v0.2.0-beta.9", "0.2.0", Some("31"), false),
            ("v0.3.0-beta.1", "0.2.0", Some("31"), true),
            ("v0.10.0", "0.9.3", None, true),
            ("v0.1.0-beta.90", "0.2.0", Some("31"), false),
            ("v0.2.0-beta.41", "0.2.0", Some("0.2.0"), false),
            ("v0.2.0", "0.2.0", Some("31"), true),
            ("v0.2.0", "0.2.0", Some("0.2.0"), false),
            ("v0.2.0-rc", "0.2.0", Some("31"), false),
            ("v0.1.0", "0.2.0", Some("31"), false),
            ("nightly", "0.2.0", Some("31"), false),
            ("v1.2", "0.2.0", Some("31"), false),
        ] {
            assert_eq!(is_newer(tag, version, build), newer, "{tag} over {version}");
        }
    }

    fn told_by(script: &str, args: &[&str]) -> Option<String> {
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/release");
        let told = Command::new("/bin/sh")
            .arg(scripts.join(script))
            .args(args)
            .output()
            .unwrap();
        let text = String::from_utf8(told.stdout).unwrap();
        told.status.success().then(|| text.trim().to_owned())
    }

    fn installed_from(tag: &str) -> Release {
        let version = env!("CARGO_PKG_VERSION");
        let build = told_by("build-of.sh", &[tag]).unwrap();
        let info = told_by("info-plist.sh", &[version, &build]).unwrap();
        let shown = plist_value(&info, "CFBundleShortVersionString").unwrap();
        let build = plist_value(&info, "CFBundleVersion");
        Release::installed(&shown, build.as_deref()).unwrap()
    }

    #[test]
    fn macos_is_told_every_tongue_a_person_can_choose() {
        let info = told_by("info-plist.sh", &["1.2.3", "4"]).unwrap();
        let (_, rest) = info.split_once("CFBundleLocalizations").unwrap();
        let (told, _) = rest.split_once("</array>").unwrap();
        for tongue in Tongue::ALL {
            let line = format!("<string>{}</string>", tongue.code());
            assert_eq!(told.contains(&line), tongue.is_ready(), "{line}");
        }
    }

    #[test]
    fn macos_gives_usta_its_own_links_and_no_others() {
        let info = told_by("info-plist.sh", &["1.2.3", "4"]).unwrap();
        let (_, rest) = info.split_once("CFBundleURLSchemes").unwrap();
        let (told, _) = rest.split_once("</array>").unwrap();
        let schemes: Vec<&str> = told.split("<string>").skip(1).collect();
        assert_eq!(schemes, ["usta</string>"]);
        assert_eq!(info.matches("CFBundleURLSchemes").count(), 1);
    }

    #[test]
    fn macos_asks_in_every_tongue_a_person_can_choose() {
        let info = told_by("info-plist.sh", &["1.2.3", "4"]).unwrap();
        let asked = info.split("<key>").filter_map(|key| {
            let (key, rest) = key.split_once("</key>")?;
            let (said, _) = rest.strip_prefix("<string>")?.split_once("</string>")?;
            key.ends_with("UsageDescription").then_some((key, said))
        });
        let asked: Vec<(&str, &str)> = asked.collect();
        assert!(asked.len() > 5, "{asked:?}");
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/tongues");
        for tongue in Tongue::ALL {
            let folder = home.join(format!("{}.lproj", tongue.code()));
            let told = std::fs::read_to_string(folder.join("InfoPlist.strings")).unwrap();
            assert_eq!(told.lines().count(), asked.len());
            for (key, said) in &asked {
                assert!(told.contains(&format!("\"{key}\" = \"")), "{key}");
                let is_english = told.contains(&format!("= \"{said}\";"));
                assert_eq!(is_english, tongue == Tongue::English, "{key}");
            }
        }
    }

    #[test]
    fn an_installed_version_is_never_offered_its_own_release() {
        let version = env!("CARGO_PKG_VERSION");
        for number in [1_u64, 28, 4_000_000_000] {
            let named = |number: u64| format!("v{version}-beta.{number}");
            let here = installed_from(&named(number));
            let offers = |tag: &str| Release::tagged(tag).unwrap().is_newer_than(&here);
            assert!(!offers(&named(number)), "its own release");
            assert!(offers(&named(number + 1)), "the next one");
            assert!(offers(&format!("v{version}")), "a tag without a number");
        }
    }

    #[test]
    fn a_tag_that_would_count_as_newer_than_every_build_is_not_published() {
        let version = env!("CARGO_PKG_VERSION");
        for rest in [
            "", "-beta", "-beta.", "-beta.0", "-beta.07", "-beta.2x", "-rc.1",
        ] {
            let tag = format!("v{version}{rest}");
            assert_eq!(told_by("build-of.sh", &[&tag]), None, "{tag}");
        }
        assert_eq!(told_by("build-of.sh", &["v0.0.1-beta.3"]), None);
    }

    #[test]
    fn a_release_is_called_by_what_makes_it_new() {
        let named = |tag: &str, here: &str, build: &str| {
            let here = Release::installed(here, Some(build)).unwrap();
            Release::tagged(tag).unwrap().name_over(&here)
        };
        assert_eq!(named("v0.6.0-beta.31", "0.5.2", "30"), "0.6");
        assert_eq!(named("v0.6.1-beta.32", "0.6.0", "31"), "0.6.1");
        assert_eq!(named("v0.6.1-beta.33", "0.6.1", "32"), "0.6.1 (33)");
        assert_eq!(named("v1.0.0", "0.6.1", "32"), "1.0");
        assert_eq!(
            Release::tagged("v0.2.0-beta.41").unwrap().name(),
            "0.2.0 (41)"
        );
    }
}
