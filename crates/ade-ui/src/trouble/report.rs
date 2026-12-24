use std::path::Path;
use std::process::{Command, Stdio};

use ade_core::veil::scrubbed_lines;
use ade_core::{Cause, Trouble};

const SYSTEM: &str = "/System/Library/CoreServices/SystemVersion.plist";
const SYSCTL: &str = "/usr/sbin/sysctl";
const CHIP: &str = "machdep.cpu.brand_string";
const LEFT_OUT: &str = "The last lines of the terminal are left out, they may hold your work.";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Versions {
    pub usta: String,
    pub build: Option<String>,
    pub macos: Option<String>,
    pub chip: Option<String>,
    pub claude: Option<String>,
}

fn chip() -> Option<String> {
    let mut asked = Command::new(SYSCTL);
    asked.args(["-n", CHIP]).stdin(Stdio::null());
    let told = ade_core::output_of(&mut asked).ok()?;
    let name = String::from_utf8_lossy(&told.stdout).trim().to_owned();
    Some(name).filter(|name| !name.is_empty())
}

impl Versions {
    pub fn read(claude: Option<String>) -> Self {
        let value = |file: &Path, key: &str| {
            let text = std::fs::read_to_string(file).ok()?;
            plist_value(&text, key)
        };
        let info = std::env::current_exe()
            .ok()
            .and_then(|exe| Some(exe.parent()?.parent()?.join("Info.plist")));
        Self {
            usta: env!("CARGO_PKG_VERSION").to_owned(),
            build: info.and_then(|info| value(&info, "CFBundleVersion")),
            macos: value(Path::new(SYSTEM), "ProductVersion"),
            chip: chip(),
            claude,
        }
    }

    pub(crate) fn usta(&self) -> String {
        let build = self.build.as_ref();
        let build = build.filter(|build| **build != self.usta);
        let build = build.map(|build| format!(" ({build})"));
        format!("{}{}", self.usta, build.unwrap_or_default())
    }

    pub(crate) fn line(&self) -> String {
        let chip = self.chip.as_ref().map(|chip| format!(" on {chip}"));
        let known = |name: &str, version: &Option<String>| {
            let version = version.as_deref().unwrap_or("unknown");
            format!("{name} {version}")
        };
        format!(
            "Usta {}, {}{}, {}",
            self.usta(),
            known("macOS", &self.macos),
            chip.unwrap_or_default(),
            known("Claude Code", &self.claude)
        )
    }
}

pub(crate) fn plist_value(text: &str, key: &str) -> Option<String> {
    let (_, after) = text.split_once(&format!("<key>{key}</key>"))?;
    let (_, after) = after.split_once("<string>")?;
    let (value, _) = after.split_once("</string>")?;
    Some(value.trim().to_owned()).filter(|value| !value.is_empty())
}

pub fn report(trouble: &Trouble, versions: &Versions) -> String {
    let mut lines = vec![
        versions.line(),
        format!("Trouble: {}", trouble.cause.brief()),
    ];
    lines.extend(trouble.code.as_ref().map(|code| format!("Code: {code}")));
    lines.push(format!(
        "Seen: {} UTC",
        trouble.since.format("%Y-%m-%d %H:%M")
    ));
    match &trouble.said {
        Some(_) if shows_the_work(&trouble.cause) => lines.push(LEFT_OUT.to_owned()),
        Some(said) => {
            lines.push("Claude Code said:".to_owned());
            lines.extend(scrubbed_lines(said).iter().map(|line| format!("> {line}")));
        }
        None => {}
    }
    lines.join("\n")
}

fn shows_the_work(cause: &Cause) -> bool {
    matches!(cause, Cause::Crashed { .. } | Cause::Killed { .. })
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;

    use super::*;

    #[test]
    fn what_is_copied_names_no_person_no_path_and_no_key() {
        let mut trouble = Trouble::new(Cause::Unknown).with_code("1").with_words(
            "Error: cannot open '/Users/dev/work/secret shop/.env' for dev@example.com\n\
             key sk-ant-api03-abc, see https://claude.ai/x?token=1, request req_01",
        );
        trouble.since = DateTime::from_timestamp(1_798_000_000, 0).unwrap();
        let versions = Versions {
            usta: "0.2.0".to_owned(),
            build: Some("31".to_owned()),
            macos: Some("15.6".to_owned()),
            chip: Some("Apple M3 Pro".to_owned()),
            claude: None,
        };
        let told = report(&trouble, &versions);
        assert_eq!(
            told,
            "Usta 0.2.0 (31), macOS 15.6 on Apple M3 Pro, Claude Code unknown\n\
             Trouble: Stopped, reason unknown\n\
             Code: 1\n\
             Seen: 2026-12-23 04:26 UTC\n\
             Claude Code said:\n\
             > Error: cannot open '<path>' for <email>\n\
             > key <key>, see https://claude.ai/x, request req_01"
        );
    }

    #[test]
    fn the_last_screen_of_a_working_agent_is_not_copied() {
        for cause in [
            Cause::Crashed { code: 1 },
            Cause::Killed { signal: Some(9) },
        ] {
            let trouble = Trouble::new(cause).with_words("let secret_total = 42;");
            let told = report(&trouble, &Versions::default());
            assert!(!told.contains("secret_total"), "{told}");
            assert!(told.ends_with(LEFT_OUT), "{told}");
        }
    }

    #[test]
    fn a_value_is_found_by_its_key() {
        let text =
            "<key>A</key><string>1</string>\n<key>ProductVersion</key>\n\t<string>15.6</string>";
        assert_eq!(plist_value(text, "ProductVersion").as_deref(), Some("15.6"));
        assert_eq!(plist_value(text, "B"), None);
    }
}
