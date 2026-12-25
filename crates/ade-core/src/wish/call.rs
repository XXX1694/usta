const KEYS: [&str; 3] = ["id_rsa", "id_ed25519", "credentials"];
const ENDINGS: [&str; 9] = [
    ".pem",
    ".p8",
    ".p12",
    ".key",
    ".jks",
    ".keystore",
    ".netrc",
    ".npmrc",
    "_history",
];
const FOLDERS: [&str; 5] = [".ssh", ".aws", ".kube", ".gnupg", ".docker"];
const PLACES: [&str; 3] = [".config/gh", ".config/gcloud", "~/Library"];
const FILES: [&str; 2] = [".pgpass", ".envrc"];
const SECRETS: [&str; 4] = ["secret", "secrets", "password", "passwords"];
const LIVE: [&str; 2] = ["production", "prod"];
const DATA: [&str; 7] = ["", "yml", "yaml", "json", "toml", "txt", "ini"];
const EXAMPLES: [&str; 4] = [".example", ".sample", ".template", ".dist"];
const ENV: &str = ".env";
const GLOBS: [char; 3] = ['*', '?', '['];

fn may_mean_the_environment(name: &str) -> bool {
    if let Some(at) = name.find(GLOBS) {
        let start = &name[..at];
        return start.starts_with('.') && (ENV.starts_with(start) || start.starts_with(ENV));
    }
    name.strip_prefix(ENV).is_some_and(|rest| {
        let is_an_example = EXAMPLES.iter().any(|end| rest.starts_with(end));
        (rest.is_empty() || rest.starts_with('.')) && !is_an_example
    })
}

fn is_named_a_secret(name: &str) -> bool {
    let (stem, ending) = name.split_once('.').unwrap_or((name, ""));
    let is_settings = LIVE.contains(&stem) && !ending.is_empty();
    (is_settings || SECRETS.contains(&stem)) && DATA.contains(&ending)
}

pub(crate) fn may_hold_a_password(word: &str) -> bool {
    word.split(['=', ':', '@', ',', '{', '}']).any(|path| {
        let name = path.rsplit('/').next().unwrap_or(path);
        may_mean_the_environment(name)
            || is_named_a_secret(name)
            || FILES.contains(&name)
            || ENDINGS.iter().any(|end| name.ends_with(end))
            || KEYS.iter().any(|key| name.contains(key))
            || PLACES.iter().any(|place| path.contains(place))
            || path.split('/').any(|part| FOLDERS.contains(&part))
    })
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Call<'a> {
    pub(crate) program: &'a str,
    pub(crate) all: &'a [String],
}

impl<'a> Call<'a> {
    pub(crate) fn has(&self, wanted: &[&str]) -> bool {
        self.all.iter().any(|word| {
            wanted.iter().any(|flag| {
                let rest = word.strip_prefix(flag);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('='))
            })
        })
    }

    pub(crate) fn words(self) -> impl Iterator<Item = &'a str> {
        self.all.iter().map(String::as_str)
    }

    pub(crate) fn flags(self) -> impl Iterator<Item = &'a str> {
        self.words().filter(|word| word.starts_with('-'))
    }

    pub(crate) fn rest(self) -> Vec<&'a str> {
        self.words().filter(|word| !word.starts_with('-')).collect()
    }

    pub(crate) fn has_letter(&self, letter: char) -> bool {
        self.flags()
            .filter(|flag| !flag.starts_with("--"))
            .any(|flag| flag[1..].contains(letter))
    }

    pub(crate) fn without_values_of(&self, flags: &[&str]) -> Vec<&'a str> {
        let mut rest = Vec::new();
        let mut words = self.words();
        while let Some(word) = words.next() {
            if flags.contains(&word) {
                words.next();
            } else if !word.starts_with('-') {
                rest.push(word);
            }
        }
        rest
    }

    pub(crate) fn value_of(&self, letter: Option<char>, long: &[&str]) -> Option<&'a str> {
        let mut words = self.words();
        while let Some(word) = words.next() {
            if let Some((name, value)) = word.split_once('=')
                && long.contains(&name)
            {
                return Some(value);
            }
            if long.contains(&word) {
                return words.next();
            }
            let short = word
                .strip_prefix('-')
                .filter(|short| !short.starts_with('-'));
            let own = short.zip(letter);
            if let Some((_, value)) = own.and_then(|(short, letter)| short.split_once(letter)) {
                return match value.is_empty() {
                    true => words.next(),
                    false => Some(value),
                };
            }
        }
        None
    }

    pub(crate) fn after(&self, count: usize) -> Call<'a> {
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
    fn a_file_with_passwords_is_known_by_its_name() {
        for word in [
            ".env",
            "HEAD:.env",
            "app/.env.local",
            ".env*",
            ".e*",
            ".en?",
            ".*",
            "a.pem",
            "~/.ssh/config",
            "~/.aws/credentials",
            "--file=.env",
            "id_ed25519.pub",
            ".npmrc",
            "~/.kube/config",
            "~/.config/gh/hosts.yml",
            "~/.docker/config.json",
            "~/.zsh_history",
            "~/Library",
            "credentials.json",
            ".git-credentials",
            "{README.md,.env}",
            "config/production.json",
            "config/prod.yml",
        ] {
            assert!(may_hold_a_password(word), "{word}");
        }
        for word in [
            ".env.example",
            "environment.rs",
            ".eslintrc.json",
            ".github/*",
            "*.md",
            "README.md",
            "ssh.md",
            "src/keys.rs",
            "--env=production",
            "docs/production.md",
        ] {
            assert!(!may_hold_a_password(word), "{word}");
        }
    }
}
