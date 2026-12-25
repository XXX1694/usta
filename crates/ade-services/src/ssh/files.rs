use std::fs;
use std::path::{Component, Path, PathBuf};

use super::pattern::{Condition, Holds, fits, may_be_shown, together};
use super::words::directive;

const DEEPEST: usize = 16;
const LARGEST: u64 = 1024 * 1024;
const MOST_BLOCKS: usize = 10_000;
const KEPT: [&str; 3] = ["hostname", "user", "port"];

#[derive(Clone, Debug)]
pub(super) struct Block {
    pub(super) conditions: Vec<Condition>,
    pub(super) declares: Vec<String>,
    pub(super) settings: Vec<(String, String)>,
    pub(super) file: PathBuf,
}

impl Block {
    pub(super) fn holds_for(&self, name: &str) -> Holds {
        together(self.conditions.iter().map(|it| it.holds_for(name)))
    }
}

pub(super) struct Reader<'a> {
    folder: PathBuf,
    home: PathBuf,
    variable: &'a dyn Fn(&str) -> Option<String>,
    open: Vec<PathBuf>,
    pub(super) blocks: Vec<Block>,
    pub(super) unread: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(
        folder: PathBuf,
        home: PathBuf,
        variable: &'a dyn Fn(&str) -> Option<String>,
    ) -> Self {
        Self {
            folder,
            home,
            variable,
            open: Vec::new(),
            blocks: Vec::new(),
            unread: 0,
        }
    }

    pub(super) fn read(&mut self, file: &Path, around: &[Condition]) {
        let whole = file.canonicalize().unwrap_or_else(|_| file.to_owned());
        let is_a_circle = self.open.contains(&whole);
        if is_a_circle || self.open.len() >= DEEPEST || self.blocks.len() >= MOST_BLOCKS {
            return;
        }
        let is_small =
            fs::metadata(&whole).is_ok_and(|about| about.is_file() && about.len() <= LARGEST);
        let Some(bytes) = is_small.then(|| fs::read(&whole).ok()).flatten() else {
            self.unread += 1;
            return;
        };
        self.open.push(whole);
        self.begins(file, around, None, Vec::new());
        for line in String::from_utf8_lossy(&bytes).lines() {
            let Some((key, words)) = directive(line) else {
                continue;
            };
            match key.as_str() {
                "host" => {
                    let names = words.iter().filter(|name| may_be_shown(name));
                    let names = names.cloned().collect();
                    self.begins(file, around, Some(Condition::Host(words)), names);
                }
                "match" => {
                    let condition = Condition::of_a_match(&words);
                    self.begins(file, around, Some(condition), Vec::new());
                }
                "include" => self.includes(file, &words, around),
                key if KEPT.contains(&key) => {
                    let value = words.into_iter().next().unwrap_or_default();
                    if let Some(block) = self.blocks.last_mut() {
                        block.settings.push((key.to_owned(), value));
                    }
                }
                _ => {}
            }
        }
        self.open.pop();
    }

    fn begins(
        &mut self,
        file: &Path,
        around: &[Condition],
        own: Option<Condition>,
        declares: Vec<String>,
    ) {
        self.blocks.push(Block {
            conditions: around.iter().cloned().chain(own).collect(),
            declares,
            settings: Vec::new(),
            file: file.to_owned(),
        });
    }

    fn includes(&mut self, file: &Path, words: &[String], around: &[Condition]) {
        let inside = self.blocks.last().map(|block| block.conditions.clone());
        let inside = inside.unwrap_or_else(|| around.to_vec());
        for word in words {
            let Some(path) = self.placed(word) else {
                self.unread += 1;
                continue;
            };
            for found in matching(&path) {
                self.read(&found, &inside);
            }
        }
        let own = inside.get(around.len()).cloned();
        self.begins(file, around, own, Vec::new());
    }

    fn placed(&self, word: &str) -> Option<PathBuf> {
        let word = self.with_variables(word)?;
        if let Some(rest) = word.strip_prefix("~/") {
            return Some(self.home.join(rest));
        }
        Some(self.folder.join(word))
    }

    fn with_variables(&self, word: &str) -> Option<String> {
        let mut told = String::new();
        let mut rest = word;
        while let Some((before, after)) = rest.split_once("${") {
            let (name, after) = after.split_once('}')?;
            told.push_str(before);
            told.push_str(&(self.variable)(name)?);
            rest = after;
        }
        told.push_str(rest);
        Some(told)
    }
}

fn matching(path: &Path) -> Vec<PathBuf> {
    let is_a_pattern = |part: &str| part.contains(['*', '?']);
    let mut found = vec![PathBuf::new()];
    let mut has_a_pattern = false;
    for part in path.components() {
        let text = part.as_os_str().to_string_lossy();
        if !matches!(part, Component::Normal(_)) || !is_a_pattern(&text) {
            for path in &mut found {
                path.push(part);
            }
            continue;
        }
        has_a_pattern = true;
        found = found
            .iter()
            .flat_map(|folder| inside(folder, &text))
            .collect();
    }
    if has_a_pattern {
        found.retain(|path| path.is_file());
    }
    found
}

fn inside(folder: &Path, pattern: &str) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let names = entries.map(|entry| entry.file_name().to_string_lossy().into_owned());
    let is_hidden = |name: &str| name.starts_with('.') && !pattern.starts_with('.');
    let mut names: Vec<String> = names
        .filter(|name| fits(pattern, name) && !is_hidden(name))
        .collect();
    names.sort();
    names.into_iter().map(|name| folder.join(name)).collect()
}
