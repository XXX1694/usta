use std::path::{Component, Path};

const PASSWORDS: [&str; 4] = [".pem", ".p8", ".p12", ".netrc"];
const KEYS: [&str; 2] = ["id_rsa", "id_ed25519"];
const EXAMPLES: [&str; 4] = [".example", ".sample", ".template", ".dist"];
const FOR_A_WHILE: [&str; 2] = ["/tmp/", "/private/tmp/"];
const NOWHERE: &str = "/dev/null";
const HOME: [&str; 3] = ["~", "$HOME", "${HOME"];

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Ground<'a> {
    pub(super) folder: Option<&'a Path>,
    pub(super) is_left: bool,
}

impl Ground<'_> {
    fn holds(&self, path: &str) -> bool {
        let path = Path::new(path);
        let climbs = path.components().any(|part| part == Component::ParentDir);
        let holds = |folder: &Path| folder.parent().is_some() && path.starts_with(folder);
        !climbs && self.folder.is_some_and(holds)
    }

    pub(super) fn is_outside(&self, path: &str) -> bool {
        if path == NOWHERE || FOR_A_WHILE.iter().any(|tmp| path.starts_with(tmp)) {
            return path.contains("/../") || path.ends_with("/..");
        }
        if path.starts_with('/') {
            return !self.holds(path);
        }
        HOME.iter().any(|home| path.starts_with(home))
            || path.split('/').any(|part| part == "..")
            || self.is_left
    }

    pub(super) fn goes_to(&mut self, to: Option<&str>) {
        self.is_left = match to {
            None => true,
            Some(to) if to.starts_with('/') => !self.holds(to),
            Some(to) => {
                let climbs = to.split('/').any(|part| part == "..");
                self.is_left || climbs || to.starts_with(['~', '$', '-'])
            }
        };
    }
}

pub(super) fn may_hold_a_password(word: &str) -> bool {
    word.split(['=', ':', '@']).any(|path| {
        let name = path.rsplit('/').next().unwrap_or(path);
        let is_env = name.strip_prefix(".env").is_some_and(|rest| {
            let is_an_example = EXAMPLES.iter().any(|end| rest.starts_with(end));
            (rest.is_empty() || rest.starts_with(['.', '*'])) && !is_an_example
        });
        is_env
            || name.ends_with(".npmrc")
            || PASSWORDS.iter().any(|end| name.ends_with(end))
            || KEYS.iter().any(|key| name.contains(key))
            || path.split('/').any(|part| matches!(part, ".ssh" | ".aws"))
    })
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Call<'a> {
    pub(super) program: &'a str,
    pub(super) all: &'a [String],
}

impl<'a> Call<'a> {
    pub(super) fn has(&self, wanted: &[&str]) -> bool {
        self.all.iter().any(|word| {
            wanted.iter().any(|flag| {
                let rest = word.strip_prefix(flag);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('='))
            })
        })
    }

    pub(super) fn flags(&self) -> impl Iterator<Item = &'a str> {
        let all = self.all.iter().map(String::as_str);
        all.filter(|word| word.starts_with('-'))
    }

    pub(super) fn rest(&self) -> Vec<&'a str> {
        let all = self.all.iter().map(String::as_str);
        all.filter(|word| !word.starts_with('-')).collect()
    }

    pub(super) fn has_letter(&self, letter: char) -> bool {
        self.flags()
            .filter(|flag| !flag.starts_with("--"))
            .any(|flag| flag[1..].contains(letter))
    }

    pub(super) fn without_values_of(&self, flags: &[&str]) -> Vec<&'a str> {
        let mut rest = Vec::new();
        let mut words = self.all.iter().map(String::as_str);
        while let Some(word) = words.next() {
            if flags.contains(&word) {
                words.next();
            } else if !word.starts_with('-') {
                rest.push(word);
            }
        }
        rest
    }

    pub(super) fn after(&self, count: usize) -> Call<'a> {
        Call {
            program: self.all.get(count.wrapping_sub(1)).map_or("", |it| it),
            all: self.all.get(count..).unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_project_is_not_outside_of_itself() {
        let folder = Path::new("/work/atlas");
        let ground = Ground {
            folder: Some(folder),
            is_left: false,
        };
        for path in ["build", "/work/atlas/build", "/tmp/x", "/dev/null", "a..b"] {
            assert!(!ground.is_outside(path), "{path}");
        }
        for path in [
            "/",
            "/work/atlas-web",
            "/work/atlas/../harbor",
            "~/x",
            "${HOME}/x",
            "../x",
            "/tmp",
            "/tmp/../etc",
        ] {
            assert!(ground.is_outside(path), "{path}");
        }
        let nowhere = Ground::default();
        assert!(nowhere.is_outside("/work/atlas/build"));
    }

    #[test]
    fn a_step_out_of_the_project_and_back_is_followed() {
        let mut ground = Ground {
            folder: Some(Path::new("/work/atlas")),
            is_left: false,
        };
        for (to, is_left) in [
            (Some("/work/atlas/app"), false),
            (Some("lib"), false),
            (Some(".."), true),
            (Some("lib"), true),
            (Some("/work/atlas"), false),
            (Some("$DIR"), true),
            (Some("/work/atlas"), false),
            (None, true),
        ] {
            ground.goes_to(to);
            assert_eq!(ground.is_left, is_left, "{to:?}");
        }
    }

    #[test]
    fn a_file_with_passwords_is_known_by_its_name() {
        for word in [
            ".env",
            "HEAD:.env",
            "app/.env.local",
            ".env*",
            "a.pem",
            "~/.ssh/config",
            "~/.aws/credentials",
            "--file=.env",
            "id_ed25519.pub",
            ".npmrc",
        ] {
            assert!(may_hold_a_password(word), "{word}");
        }
        for word in [
            ".env.example",
            "environment.rs",
            ".envrc.md",
            "README.md",
            "ssh.md",
        ] {
            assert!(!may_hold_a_password(word), "{word}");
        }
    }
}
