use std::path::{Path, PathBuf};

use ade_git::{Unkept, secrets_unkept};
use serde_json::Value;

use crate::denial::asks_first;

const EVERYTHING: [&str; 5] = ["-A", "--all", "-u", "--update", "."];
const NEXT_IS_A_FOLDER: &str = "-C";

#[derive(Debug, Default, PartialEq, Eq)]
struct Takes {
    folder: Option<PathBuf>,
    commits: bool,
    every_known: bool,
    everything: bool,
    named: Vec<String>,
}

pub(crate) fn verdict(tool: &str, input: &Value, folder: &Path) -> Option<Value> {
    let command = input.get("command").and_then(Value::as_str)?;
    if tool != "Bash" {
        return None;
    }
    let secret = parts(command).find_map(|part| taken_by(&part, folder))?;
    Some(asks_first(&reason(&secret)))
}

fn reason(secret: &str) -> String {
    format!("{secret} looks private, and this would put it into a commit.")
}

fn parts(command: &str) -> impl Iterator<Item = Takes> {
    let parts = command.split([';', '&', '|', '\n', '(', ')', '`']);
    parts.filter_map(takes)
}

fn takes(part: &str) -> Option<Takes> {
    let words = part.split_whitespace();
    let words = words.map(|word| word.trim_matches(['"', '\'']));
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
        }
        if !word.starts_with('-') {
            takes.named.push(word.to_owned());
        }
    }
    Some(takes)
}

fn taken_by(takes: &Takes, folder: &Path) -> Option<String> {
    let folder = match &takes.folder {
        Some(other) => folder.join(other),
        None => folder.to_path_buf(),
    };
    let Unkept {
        staged,
        changed,
        new,
    } = secrets_unkept(&folder).ok()?;
    let is_named = |path: &String| takes.named.iter().any(|name| is_within(path, name));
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

    fn read(command: &str) -> Vec<Takes> {
        parts(command).collect()
    }

    #[test]
    fn what_a_command_puts_into_a_commit_is_read_from_its_words() {
        let all = read("git add -A && git commit -m 'Add a cart'");
        assert!(all[0].everything && !all[0].commits);
        assert!(all[1].commits && !all[1].every_known);
        assert!(read("cd shop; git -C web commit -am wip")[0].every_known);
        assert_eq!(
            read("git -C web add .")[0].folder.as_deref(),
            Some(Path::new("web"))
        );
        assert!(!read("git commit --amend --no-edit")[0].every_known);
        assert_eq!(read("git add src/cart.rs")[0].named, ["src/cart.rs"]);
        for other in ["git status", "git log -a", "npm add git", "echo commit"] {
            assert!(read(other).is_empty(), "{other}");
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
