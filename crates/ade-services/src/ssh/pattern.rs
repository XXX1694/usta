const NOT: char = '!';
const SPOKEN_BY_A_SHELL: [char; 14] = [
    '`', '$', '\'', '"', '\\', ';', '|', '&', '<', '>', '(', ')', '{', '}',
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holds {
    Yes,
    No,
    Perhaps,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Condition {
    Host(Vec<String>),
    Match(Vec<Asked>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Anything,
    Named(Vec<String>),
    Unknown,
}

impl Condition {
    pub(super) fn of_a_match(words: &[String]) -> Self {
        let mut asked = Vec::new();
        let mut words = words.iter();
        while let Some(word) = words.next() {
            let (key, given) = match word.split_once('=') {
                Some((key, given)) => (key, Some(given.to_owned())),
                None => (word.as_str(), None),
            };
            asked.push(match key.to_ascii_lowercase().as_str() {
                "all" => Asked::Anything,
                "canonical" | "final" => Asked::Unknown,
                "originalhost" => {
                    let given = given.or_else(|| words.next().cloned());
                    let names = given.unwrap_or_default();
                    let names: Vec<String> = names.split(',').map(str::to_owned).collect();
                    match names.iter().all(|name| is_exact(name)) {
                        true => Asked::Named(names),
                        false => Asked::Unknown,
                    }
                }
                _ => {
                    if given.is_none() {
                        words.next();
                    }
                    Asked::Unknown
                }
            });
        }
        Self::Match(asked)
    }

    pub(super) fn holds_for(&self, name: &str) -> Holds {
        match self {
            Self::Host(patterns) => match is_among(patterns, name) {
                true => Holds::Yes,
                false => Holds::No,
            },
            Self::Match(asked) => {
                let all = asked.iter().map(|asked| match asked {
                    Asked::Anything => Holds::Yes,
                    Asked::Named(names) if names.iter().any(|known| known == name) => Holds::Yes,
                    Asked::Named(_) => Holds::No,
                    Asked::Unknown => Holds::Perhaps,
                });
                together(all)
            }
        }
    }
}

pub(super) fn together(all: impl IntoIterator<Item = Holds>) -> Holds {
    let mut told = Holds::Yes;
    for one in all {
        match one {
            Holds::No => return Holds::No,
            Holds::Perhaps => told = Holds::Perhaps,
            Holds::Yes => {}
        }
    }
    told
}

pub(super) fn is_exact(name: &str) -> bool {
    !name.is_empty() && !name.contains(['*', '?', NOT])
}

pub(super) fn may_be_shown(name: &str) -> bool {
    let is_odd = |letter: char| {
        letter.is_whitespace() || letter.is_control() || SPOKEN_BY_A_SHELL.contains(&letter)
    };
    is_exact(name) && !name.starts_with('-') && !name.contains(is_odd)
}

fn is_among(patterns: &[String], name: &str) -> bool {
    let mut is_named = false;
    for pattern in patterns {
        match pattern.strip_prefix(NOT) {
            Some(never) if fits(never, name) => return false,
            Some(_) => {}
            None => is_named |= fits(pattern, name),
        }
    }
    is_named
}

pub(super) fn fits(pattern: &str, name: &str) -> bool {
    let (pattern, name): (Vec<char>, Vec<char>) =
        (pattern.chars().collect(), name.chars().collect());
    let (mut at, mut from) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while from < name.len() {
        match pattern.get(at) {
            Some('*') => {
                star = Some((at, from));
                at += 1;
            }
            Some(letter) if *letter == '?' || *letter == name[from] => {
                at += 1;
                from += 1;
            }
            _ => {
                let Some((back, taken)) = star else {
                    return false;
                };
                star = Some((back, taken + 1));
                at = back + 1;
                from = taken + 1;
            }
        }
    }
    pattern[at..].iter().all(|letter| *letter == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_fit_as_in_openssh() {
        for (pattern, name) in [
            ("*", ""),
            ("*", "shop"),
            ("shop-?", "shop-1"),
            ("*.example.com", "a.b.example.com"),
            ("s*p*", "shop"),
            ("shop", "shop"),
        ] {
            assert!(fits(pattern, name), "{pattern} {name}");
        }
        for (pattern, name) in [
            ("shop-?", "shop-"),
            ("*.example.com", "example.com"),
            ("shop", "shops"),
            ("", "shop"),
        ] {
            assert!(!fits(pattern, name), "{pattern} {name}");
        }
    }
}
