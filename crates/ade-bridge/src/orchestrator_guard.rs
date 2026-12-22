use std::collections::HashMap;

use serde_json::Value;

use crate::denial::denied;
use crate::shell_steps::{Step, steps};

pub const REASON: &str = "This session orchestrates: it does not write code itself. Give this \
edit to a subagent with the Agent tool; edits made by subagents are allowed.";

const CODE: [&str; 23] = [
    "rs", "ts", "tsx", "js", "jsx", "mjs", "py", "go", "swift", "kt", "java", "dart", "c", "cc",
    "cpp", "h", "cs", "rb", "php", "sh", "scss", "vue", "svelte",
];
const DATA: [&str; 7] = ["json", "yaml", "yml", "toml", "sql", "html", "css"];
const BUILT: [&str; 7] = [
    "target",
    "build",
    "dist",
    "out",
    "coverage",
    ".next",
    "node_modules",
];
const SCRATCH: [&str; 5] = [
    "/tmp",
    "/private/tmp",
    "/var/folders",
    "/private/var/folders",
    "/dev",
];
const OWN_FOLDER: &str = "/.claude/projects/";
const KEYWORDS: [&str; 9] = [
    "do", "then", "else", "elif", "if", "while", "until", "!", "{",
];
const WRAPPERS: [&str; 10] = [
    "sudo", "env", "command", "builtin", "time", "nohup", "exec", "nice", "timeout", "xargs",
];
const DECLARATIONS: [&str; 4] = ["export", "local", "declare", "readonly"];

pub fn verdict(tool_name: &str, input: &Value) -> Option<Value> {
    let refused = match tool_name {
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => ["file_path", "notebook_path"]
            .into_iter()
            .find_map(|field| input.get(field).and_then(Value::as_str))
            .is_some_and(|path| !is_markdown(path) && !is_temporary(path)),
        "Bash" => input
            .get("command")
            .and_then(Value::as_str)
            .is_some_and(writes_code),
        _ => false,
    };
    refused.then(|| denied(REASON))
}

fn writes_code(command: &str) -> bool {
    let Some(steps) = steps(command) else {
        return false;
    };
    let mut shell = Shell {
        has_heredoc: command.contains("<<"),
        ..Shell::default()
    };
    steps.iter().any(|step| shell.writes_code(step))
}

#[derive(Default)]
struct Shell {
    in_scratch: bool,
    has_heredoc: bool,
    fed_by_hand: bool,
    variables: HashMap<String, Option<String>>,
}

impl Shell {
    fn writes_code(&mut self, step: &Step) -> bool {
        self.remember(&step.words);
        let words = program(&step.words);
        if let Some("cd" | "pushd") = words.first().map(String::as_str) {
            self.enter(words.get(1).map(String::as_str));
        }
        let by_hand = self.is_by_hand(words);
        let writes = step.writes.iter().any(|path| self.is_code(path, by_hand))
            || self.edits_in_place(words);
        self.fed_by_hand = by_hand;
        writes
    }

    fn is_by_hand(&self, words: &[String]) -> bool {
        let Some((program, arguments)) = words.split_first() else {
            return true;
        };
        let mut said = arguments.iter().filter(|word| !word.starts_with('-'));
        match base_name(program) {
            ":" | "true" => true,
            "cat" => self.has_heredoc && said.next().is_none(),
            "echo" => said.any(|word| !word.starts_with('$')),
            "printf" => said.any(|word| !word.starts_with(['$', '%'])),
            _ => false,
        }
    }

    fn remember(&mut self, words: &[String]) {
        if let [first, name, _, item, ..] = words
            && first == "for"
        {
            if let Some(item) = self.resolved(item) {
                self.variables.insert(name.clone(), Some(item));
            }
            return;
        }
        for word in words {
            if DECLARATIONS.contains(&word.as_str()) {
                continue;
            }
            let Some((name, value)) = assignment(word) else {
                break;
            };
            let value = self.resolved(value);
            self.variables.insert(name.to_owned(), value);
        }
    }

    fn enter(&mut self, folder: Option<&str>) {
        self.in_scratch = match folder {
            None => false,
            Some("-") => true,
            Some(folder) => self.leads_away(folder),
        };
    }

    fn leads_away(&self, folder: &str) -> bool {
        self.resolved(folder)
            .is_none_or(|folder| self.is_scratch(&folder))
    }

    fn resolved(&self, path: &str) -> Option<String> {
        if !path.starts_with('$') {
            return Some(path.to_owned());
        }
        let (name, rest) = variable(path)?;
        let value = self.variables.get(name)?.as_ref()?;
        Some(format!("{value}{rest}"))
    }

    fn is_scratch(&self, path: &str) -> bool {
        if path.starts_with('/') {
            return is_temporary(path);
        }
        self.in_scratch && !path.starts_with('~')
    }

    fn is_code(&self, path: &str, by_hand: bool) -> bool {
        self.resolved(path).is_some_and(|path| {
            let kind = extension(&path);
            let kind = kind.as_str();
            let written = CODE.contains(&kind) || (by_hand && DATA.contains(&kind));
            written && !self.is_scratch(&path) && !is_built(&path)
        })
    }

    fn is_free(&self, path: &str) -> bool {
        if let Some(path) = self.resolved(path) {
            return is_markdown(&path) || self.is_scratch(&path);
        }
        variable(path)
            .is_some_and(|(name, _)| name.contains("TMP") || self.variables.contains_key(name))
    }

    fn edits_in_place(&self, words: &[String]) -> bool {
        let Some((program_word, arguments)) = words.split_first() else {
            return false;
        };
        match base_name(program_word) {
            "sed" | "gsed" => sed_files(arguments).is_some_and(|files| self.any_kept(&files)),
            "perl" => perl_files(arguments).is_some_and(|files| self.any_kept(&files)),
            "git" => self.git_applies(arguments),
            "patch" => {
                !self.in_scratch
                    && !arguments.iter().any(|word| {
                        matches!(
                            word.as_str(),
                            "--dry-run" | "--check" | "-C" | "--version" | "-v" | "--help"
                        )
                    })
            }
            "tee" => arguments
                .iter()
                .any(|word| !word.starts_with('-') && self.is_code(word, self.fed_by_hand)),
            "find" => {
                let searches_scratch = arguments.first().is_some_and(|root| self.is_free(root));
                let command = arguments
                    .iter()
                    .position(|word| matches!(word.as_str(), "-exec" | "-execdir"))
                    .map(|at| program(&arguments[at + 1..]))
                    .filter(|words| words.first().is_some_and(|word| base_name(word) != "find"));
                !searches_scratch && command.is_some_and(|words| self.edits_in_place(words))
            }
            _ => false,
        }
    }

    fn any_kept(&self, files: &[&str]) -> bool {
        files.is_empty() || files.iter().any(|path| !self.is_free(path))
    }

    fn git_applies(&self, arguments: &[String]) -> bool {
        let mut in_scratch = self.in_scratch;
        let mut words = arguments.iter().map(String::as_str);
        while let Some(word) = words.next() {
            match word {
                "-C" => in_scratch = words.next().is_some_and(|folder| self.leads_away(folder)),
                "-c" => {
                    words.next();
                }
                "apply" => {
                    return !in_scratch
                        && !words.any(|word| {
                            matches!(
                                word,
                                "--check" | "--stat" | "--numstat" | "--summary" | "--cached"
                            )
                        });
                }
                option if option.starts_with('-') => {}
                _ => return false,
            }
        }
        false
    }
}

fn sed_files(arguments: &[String]) -> Option<Vec<&str>> {
    let mut in_place = false;
    let mut scripted = false;
    let mut files = Vec::new();
    let mut words = arguments.iter().map(String::as_str).peekable();
    while let Some(word) = words.next() {
        if word.starts_with("--in-place") {
            in_place = true;
        } else if word.len() > 1 && word.starts_with('-') && !word.starts_with("--") {
            for (at, letter) in word.char_indices().skip(1) {
                let last = at + letter.len_utf8() == word.len();
                match letter {
                    'i' | 'I' => {
                        in_place = true;
                        if last {
                            words.next_if(|next| next.is_empty() || next.starts_with('.'));
                        }
                        break;
                    }
                    'e' | 'f' => {
                        scripted = true;
                        if last {
                            words.next();
                        }
                        break;
                    }
                    _ => {}
                }
            }
        } else if word != "--" && !matches!(word, ";" | "+" | "{}") {
            files.push(word);
        }
    }
    if !scripted && !files.is_empty() {
        files.remove(0);
    }
    in_place.then_some(files)
}

fn perl_files(arguments: &[String]) -> Option<Vec<&str>> {
    let mut in_place = false;
    let mut words = arguments.iter().map(String::as_str);
    let mut files = Vec::new();
    while let Some(word) = words.next() {
        let Some(switches) = word.strip_prefix('-').filter(|rest| !rest.is_empty()) else {
            files.push(word);
            break;
        };
        for (at, letter) in switches.char_indices() {
            let last = at + letter.len_utf8() == switches.len();
            match letter {
                'i' => {
                    in_place = true;
                    if !switches[at + 1..].starts_with(['p', 'n', 'e']) {
                        break;
                    }
                }
                'e' | 'E' => {
                    if last {
                        words.next();
                    }
                    break;
                }
                'M' | 'm' | 'I' | 'x' | 'C' | 'D' | 'F' => break,
                _ => {}
            }
        }
    }
    files.extend(words);
    in_place.then_some(files)
}

fn program(words: &[String]) -> &[String] {
    let mut rest = words;
    let mut wrapped = false;
    while let Some((word, following)) = rest.split_first() {
        let wraps = WRAPPERS.contains(&base_name(word));
        let belongs = wrapped
            && (word.starts_with('-')
                || word == "{}"
                || word.starts_with(|c: char| c.is_ascii_digit()));
        if !wraps && !belongs && !KEYWORDS.contains(&word.as_str()) && assignment(word).is_none() {
            break;
        }
        wrapped |= wraps;
        rest = following;
    }
    rest
}

fn assignment(word: &str) -> Option<(&str, &str)> {
    let (name, value) = word.split_once('=')?;
    let named = name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(is_name);
    named.then_some((name, value))
}

fn variable(path: &str) -> Option<(&str, &str)> {
    let after = path.strip_prefix('$')?;
    let (braced, body) = after
        .strip_prefix('{')
        .map_or((false, after), |body| (true, body));
    let end = body.find(|letter| !is_name(letter)).unwrap_or(body.len());
    let (name, rest) = body.split_at(end);
    let rest = if braced {
        rest.strip_prefix('}')?
    } else {
        rest
    };
    (!name.is_empty()).then_some((name, rest))
}

fn is_name(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || letter == '_'
}

fn is_temporary(path: &str) -> bool {
    path.contains(OWN_FOLDER)
        || SCRATCH.iter().any(|root| {
            path.strip_prefix(root)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
}

fn is_built(path: &str) -> bool {
    path.rsplit('/')
        .skip(1)
        .any(|folder| BUILT.contains(&folder))
}

fn is_markdown(path: &str) -> bool {
    matches!(extension(path).as_str(), "md" | "mdx")
}

fn extension(path: &str) -> String {
    base_name(path)
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_lowercase())
        .unwrap_or_default()
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[cfg(test)]
mod tests;
