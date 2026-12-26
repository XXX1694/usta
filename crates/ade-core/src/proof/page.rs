use std::fmt::Write as _;

use super::check::verdict;
use super::{Proof, ProvenChange, SeenOnDevice, short};

const SCREENS: [&str; 14] = [
    "html",
    "css",
    "scss",
    "tsx",
    "jsx",
    "vue",
    "svelte",
    "swift",
    "dart",
    "kt",
    "xml",
    "xib",
    "storyboard",
    "astro",
];
const SHARED: &str =
    "Another session worked in this folder at the same time, its changes may be counted here";

pub fn is_of_a_screen(path: &str) -> bool {
    SCREENS.contains(&path.rsplit('.').next().unwrap_or_default())
}

impl Proof {
    pub fn is_proven(&self) -> bool {
        self.unproven().is_empty()
    }

    pub fn unproven(&self) -> Vec<String> {
        let standing = self.standing();
        let troubled = standing.troubled.iter();
        let mut open: Vec<String> = troubled.map(|check| check.trouble()).collect();
        let failed = self.seen.iter().filter(|seen| seen.passed == Some(false));
        open.extend(failed.map(|seen| format!("Seen to fail on the device: {}", seen.what)));
        if self.changes.is_empty() {
            return open;
        }
        if standing.holds.is_empty() {
            if open.is_empty() {
                open.push("No check has passed since the last change".to_owned());
            }
        } else if open.is_empty() {
            let stale = standing.stale.iter();
            open.extend(stale.map(|check| {
                let run = short(&check.command);
                format!("`{run}` was not run again after the last change")
            }));
            let parts = standing.parts.iter();
            open.extend(parts.map(|check| {
                let run = short(&check.command);
                format!("`{run}` runs only a part, the rest was not run")
            }));
        }
        let on_a_screen = |change: &&ProvenChange| is_of_a_screen(&change.path);
        let shown = self.changes.iter().filter(on_a_screen).count();
        let was_seen = |seen: &SeenOnDevice| seen.passed == Some(true) && !seen.is_outdated;
        if shown > 0 && !self.seen.iter().any(was_seen) {
            let unseen = "Files of a screen changed, and nobody has looked at it on a device since";
            open.push(unseen.to_owned());
        }
        if self.shared {
            open.push(SHARED.to_owned());
        }
        open
    }

    pub fn markdown(&self) -> String {
        let mut text = format!("# {}\n\n", short(&self.asked));
        let minutes = (self.ended_at - self.began_at).num_seconds().max(0);
        let _ = writeln!(
            text,
            "{}, {} min {} s{}",
            self.began_at.format("%Y-%m-%d %H:%M UTC"),
            minutes / 60,
            minutes % 60,
            match self.helpers {
                0 => String::new(),
                1 => ", 1 agent".to_owned(),
                many => format!(", {many} agents"),
            }
        );
        if let Some(said) = &self.said {
            let _ = writeln!(text, "\n> {}", short(said));
        }
        section(&mut text, "Changed", &self.changes, |change| {
            format!("`{}` +{} −{}", change.path, change.added, change.removed)
        });
        section(&mut text, "Checks of the project", &self.checks, |check| {
            format!("{}: `{}` {}", check.name, check.command, check.verdict())
        });
        section(&mut text, "Run by the agent", &self.ran, |check| {
            format!("`{}` {}", short(&check.command), check.verdict())
        });
        section(&mut text, "Seen on a device", &self.seen, |seen| {
            let picture = seen.picture.as_ref();
            let picture =
                picture.map_or_else(String::new, |file| format!(" ([picture](<{file}>))"));
            let passed = seen.passed.map_or("", |passed| verdict(passed));
            format!("{} {passed}{picture}", seen.what)
        });
        section(&mut text, "Not proven", &self.unproven(), String::clone);
        text
    }
}

fn section<T>(text: &mut String, title: &str, items: &[T], line: impl Fn(&T) -> String) {
    if items.is_empty() {
        return;
    }
    let _ = writeln!(text, "\n## {title}\n");
    for item in items {
        let _ = writeln!(text, "- {}", line(item).trim_end());
    }
}
