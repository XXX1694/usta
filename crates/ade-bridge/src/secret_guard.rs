use std::path::{Component, Path, PathBuf};

use ade_git::{Unkept, root_of, secrets_ignored, secrets_unkept};
use ade_words as say;
use serde_json::Value;

use crate::denial::asks_first;

const EVERYTHING: [&str; 5] = ["-A", "--all", "-u", "--update", "."];
const FROM_THE_ROOT: &str = ":/";
const NEXT_IS_A_FOLDER: &str = "-C";
const GOES_ELSEWHERE: [&str; 2] = ["cd", "pushd"];
const PARTS_END_AT: [char; 7] = [';', '&', '|', '\n', '(', ')', '`'];

#[derive(Debug, Default, PartialEq, Eq)]
struct Takes {
    folder: Option<PathBuf>,
    commits: bool,
    every_known: bool,
    everything: bool,
    also_ignored: bool,
    named: Vec<String>,
}

pub(crate) fn verdict(tool: &str, input: &Value, folder: &Path) -> Option<Value> {
    let command = input.get("command").and_then(Value::as_str)?;
    if tool != "Bash" {
        return None;
    }
    let all = read(command, folder);
    let secret = all.iter().find_map(|(here, takes)| taken_by(takes, here))?;
    Some(asks_first(&say::wish::commits_a_secret(secret)))
}

fn read(command: &str, folder: &Path) -> Vec<(PathBuf, Takes)> {
    let (mut here, mut outside, mut found) = (folder.to_path_buf(), Vec::new(), Vec::new());
    let mut rest = command;
    loop {
        let end = rest.find(PARTS_END_AT);
        let words = words(&rest[..end.unwrap_or(rest.len())]);
        if let Some(other) = goes_to(&words) {
            here.push(other);
        } else if let Some(takes) = takes(&words) {
            found.push((here.clone(), takes));
        }
        let Some(end) = end else {
            return found;
        };
        match rest.as_bytes()[end] {
            b'(' => outside.push(here.clone()),
            b')' => here = outside.pop().unwrap_or(here),
            _ => {}
        }
        rest = &rest[end + 1..];
    }
}

fn words(part: &str) -> Vec<String> {
    let (mut words, mut word, mut within) = (Vec::new(), String::new(), None);
    let mut letters = part.chars();
    while let Some(letter) = letters.next() {
        match (within, letter) {
            (Some(quote), _) if letter == quote => within = None,
            (None, '"' | '\'') => within = Some(letter),
            (None, '\\') => word.extend(letters.next()),
            (None, _) if letter.is_whitespace() => words.push(std::mem::take(&mut word)),
            _ => word.push(letter),
        }
    }
    words.push(word);
    words.retain(|word| !word.is_empty());
    words
}

fn goes_to(words: &[String]) -> Option<PathBuf> {
    let (deed, others) = words.split_first()?;
    let folder = others.iter().find(|word| !word.starts_with('-'));
    let folder = folder.filter(|_| GOES_ELSEWHERE.contains(&deed.as_str()))?;
    let at_home = folder.strip_prefix("~/").zip(std::env::home_dir());
    Some(at_home.map_or_else(|| folder.into(), |(rest, home)| home.join(rest)))
}

fn takes(words: &[String]) -> Option<Takes> {
    let words = words.iter().map(String::as_str);
    let mut words = words.skip_while(|word| *word != "git" && !word.ends_with("/git"));
    words.next()?;
    let mut takes = Takes::default();
    let deed = loop {
        match words.next()? {
            NEXT_IS_A_FOLDER => takes.folder = words.next().map(PathBuf::from),
            flag if flag.starts_with('-') => {}
            deed => break deed,
        }
    };
    takes.commits = match deed {
        "add" | "stage" => false,
        "commit" => true,
        _ => return None,
    };
    for word in words {
        let is_short = word.starts_with('-') && !word.starts_with("--");
        if takes.commits {
            takes.every_known |= word == "--all" || is_short && word.contains('a');
        } else {
            takes.everything |= EVERYTHING.contains(&word) || word.contains('*');
            takes.everything |= is_short && word.contains('A');
            takes.also_ignored |= word == "--force" || is_short && word.contains('f');
        }
        if !word.starts_with('-') {
            takes.named.push(word.to_owned());
        }
    }
    Some(takes)
}

fn taken_by(takes: &Takes, here: &Path) -> Option<String> {
    let folder = match &takes.folder {
        Some(other) => here.join(other),
        None => here.to_path_buf(),
    };
    let Unkept {
        staged,
        changed,
        mut new,
    } = secrets_unkept(&folder).ok()?;
    if takes.also_ignored {
        new.extend(secrets_ignored(&folder).unwrap_or_default());
    }
    let root = root_of(&folder);
    let folder = folder.canonicalize().unwrap_or(folder);
    let is_under = |path: &str, name: &str| {
        let root = root.as_deref();
        root.is_some_and(|root| root.join(path).starts_with(meant(root, &folder, name)))
    };
    let is_named = |path: &String| {
        let mut named = takes.named.iter();
        named.any(|name| is_within(path, name) || is_under(path, name))
    };
    let staged = staged.into_iter().filter(|_| takes.commits);
    let every_known = takes.everything || takes.every_known;
    let changed = changed
        .into_iter()
        .filter(|path| every_known || is_named(path));
    let new = new
        .into_iter()
        .filter(|path| takes.everything || is_named(path));
    staged.chain(changed).chain(new).next()
}

fn meant(root: &Path, folder: &Path, name: &str) -> PathBuf {
    let whole = match name.strip_prefix(FROM_THE_ROOT) {
        Some(rest) => root.join(rest),
        None => folder.join(name),
    };
    let mut meant = PathBuf::new();
    for part in whole.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => drop(meant.pop()),
            other => meant.push(other),
        }
    }
    meant
}

fn is_within(path: &str, name: &str) -> bool {
    let name = name.trim_start_matches("./").trim_end_matches('/');
    let below = |whole: &str, part: &str| {
        let rest = whole.strip_suffix(part);
        rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
    };
    let is_a_folder = path
        .strip_prefix(name)
        .is_some_and(|rest| rest.starts_with('/'));
    !name.is_empty() && (is_a_folder || below(path, name) || below(name, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reads(command: &str) -> Vec<Takes> {
        let all = read(command, Path::new("/work/shop")).into_iter();
        all.map(|(_, takes)| takes).collect()
    }

    #[test]
    fn what_a_command_puts_into_a_commit_is_read_from_its_words() {
        let all = reads("git add -A && git commit -m 'Add a cart'");
        assert!(all[0].everything && !all[0].commits);
        assert!(all[1].commits && !all[1].every_known);
        assert!(reads("cd shop; git -C web commit -am wip")[0].every_known);
        assert_eq!(
            reads("git -C web add .")[0].folder.as_deref(),
            Some(Path::new("web"))
        );
        assert!(!reads("git commit --amend --no-edit")[0].every_known);
        assert_eq!(reads("git add src/cart.rs")[0].named, ["src/cart.rs"]);
        for forced in ["git add -f .env", "git add --force .env", "git add -Af"] {
            assert!(reads(forced)[0].also_ignored, "{forced}");
        }
        assert!(!reads("git add .env")[0].also_ignored);
        for other in ["git status", "git log -a", "npm add git", "echo commit"] {
            assert!(reads(other).is_empty(), "{other}");
        }
    }

    #[test]
    fn a_command_is_read_where_it_runs() {
        for (command, wanted) in [
            ("git add -A", "/work/shop"),
            ("cd ../port && git add -A", "/work/shop/../port"),
            ("cd '/work/two words' && git add -A", "/work/two words"),
            ("cd /work/two\\ words; git add -A", "/work/two words"),
            ("(cd web && make) && git add -A", "/work/shop"),
            ("(cd web && git add -A)", "/work/shop/web"),
        ] {
            let all = read(command, Path::new("/work/shop"));
            assert_eq!(all[0].0, Path::new(wanted), "{command}");
        }
    }

    #[test]
    fn every_way_to_write_a_folder_means_the_folder() {
        let (root, web) = (Path::new("/work/shop"), Path::new("/work/shop/web"));
        for (folder, name, wanted) in [
            (root, "./", "/work/shop"),
            (root, "./.", "/work/shop"),
            (web, "..", "/work/shop"),
            (web, "../", "/work/shop"),
            (web, ":/", "/work/shop"),
            (web, ":/api", "/work/shop/api"),
            (web, "/work/shop", "/work/shop"),
            (web, "../api/../web/src", "/work/shop/web/src"),
        ] {
            assert_eq!(meant(root, folder, name), Path::new(wanted), "{name}");
        }
    }

    #[test]
    fn a_name_reaches_the_file_itself_and_what_lies_in_a_folder() {
        for (path, name) in [
            (".env", ".env"),
            (".env", "./.env"),
            ("web/.env", ".env"),
            ("web/.env", "web/"),
            ("web/.env", "/work/shop/web/.env"),
        ] {
            assert!(is_within(path, name), "{path} {name}");
        }
        for (path, name) in [("web/.env", "we"), (".env", "x.env"), (".env", "")] {
            assert!(!is_within(path, name), "{path} {name}");
        }
    }
}
