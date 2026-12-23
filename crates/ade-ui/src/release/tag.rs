use serde_json::Value;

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
pub(crate) struct Release {
    number: Number,
    step: Step,
}

impl Release {
    pub(crate) fn installed(version: &str, build: Option<&str>) -> Option<Self> {
        Some(Self {
            number: number(version)?,
            step: Step::of(build).unwrap_or(Step::Final),
        })
    }

    pub(crate) fn tagged(tag: &str) -> Option<Self> {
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

    pub(crate) fn is_newer_than(&self, here: &Self) -> bool {
        if self.number != here.number {
            return self.number > here.number;
        }
        match (self.step, here.step) {
            (Step::Beta(theirs), Step::Beta(ours)) => theirs > ours,
            (Step::Final, Step::Beta(_)) => true,
            _ => false,
        }
    }

    pub(crate) fn name(&self) -> String {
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

pub(super) fn tag_in(answer: &str) -> Option<String> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let tag = answer.get("tag_name")?.as_str()?;
    Release::tagged(tag).map(|_| tag.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn only_a_name_of_a_release_is_taken_from_the_answer() {
        let answer = r#"{"tag_name":"v0.2.0-beta.41","html_url":"https://example.com"}"#;
        assert_eq!(tag_in(answer).as_deref(), Some("v0.2.0-beta.41"));
        for odd in ["", "[]", r#"{"tag_name":7}"#, r#"{"tag_name":"<script>"}"#] {
            assert_eq!(tag_in(odd), None, "{odd}");
        }
        let named = Release::tagged("v0.2.0-beta.41").unwrap().name();
        assert_eq!(named, "0.2.0 (41)");
    }
}
